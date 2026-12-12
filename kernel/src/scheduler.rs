use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::global_asm;
use spin::Mutex;

use crate::serial_println;

const STACK_SIZE: usize = 8 * 1024; // 8 KiB per kernel thread

global_asm!(
    ".global switch_context",
    "switch_context:",
    "push rbp",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov [rdi], rsp",
    "mov rsp, rsi",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "pop rbp",
    "ret",
);

extern "C" {
    fn switch_context(old_rsp: *mut u64, new_rsp: u64);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Finished,
}

pub struct Task {
    pub id: usize,
    pub name: &'static str,
    pub state: TaskState,
    rsp: u64,
    entry: Option<fn()>,
    _stack: Vec<u8>,
}

struct Scheduler {
    tasks: Vec<Box<Task>>,
    ready_queue: VecDeque<usize>,
    current: usize,
}

static SCHEDULER: Mutex<Option<Scheduler>> = Mutex::new(None);

pub fn init() {
    let kernel_task = Box::new(Task {
        id: 0,
        name: "kernel_main",
        state: TaskState::Running,
        rsp: 0,
        entry: None,
        _stack: Vec::new(),
    });

    let mut tasks = Vec::new();
    tasks.push(kernel_task);

    *SCHEDULER.lock() = Some(Scheduler {
        tasks,
        ready_queue: VecDeque::new(),
        current: 0,
    });
}

pub fn spawn(name: &'static str, entry: fn()) -> usize {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut guard = SCHEDULER.lock();
        let sched = guard.as_mut().expect("scheduler not initialized");
        let id = sched.tasks.len();

        let mut stack = vec![0u8; STACK_SIZE];
        let stack_top = (stack.as_mut_ptr() as u64 + STACK_SIZE as u64) & !0xF;

        // Layout expected by switch_context (6 pops + ret) and System V ABI (rsp % 16 == 8 on entry)
        unsafe {
            *((stack_top - 8) as *mut u64) = 0;
            *((stack_top - 16) as *mut u64) = task_trampoline as *const () as u64;
        }
        let initial_rsp = stack_top - 64;

        sched.tasks.push(Box::new(Task {
            id,
            name,
            state: TaskState::Ready,
            rsp: initial_rsp,
            entry: Some(entry),
            _stack: stack,
        }));
        sched.ready_queue.push_back(id);
        id
    })
}

pub fn yield_now() {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let switch_pair = {
            let mut guard = SCHEDULER.lock();
            let sched = match guard.as_mut() {
                Some(s) => s,
                None => return,
            };

            let mut next_id = None;
            while let Some(candidate) = sched.ready_queue.pop_front() {
                if sched.tasks[candidate].state == TaskState::Ready {
                    next_id = Some(candidate);
                    break;
                }
            }

            let next_id = match next_id {
                Some(id) => id,
                None => return,
            };

            let old_id = sched.current;
            if sched.tasks[old_id].state == TaskState::Running {
                sched.tasks[old_id].state = TaskState::Ready;
                sched.ready_queue.push_back(old_id);
            }

            sched.tasks[next_id].state = TaskState::Running;
            sched.current = next_id;

            let old_rsp_ptr: *mut u64 = &mut sched.tasks[old_id].rsp;
            let new_rsp: u64 = sched.tasks[next_id].rsp;
            (old_rsp_ptr, new_rsp)
        };

        // Lock is dropped here so the next thread can safely call yield_now()
        unsafe {
            switch_context(switch_pair.0, switch_pair.1);
        }
    });
}

pub fn has_ready_tasks() -> bool {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let guard = SCHEDULER.lock();
        guard
            .as_ref()
            .map(|s| !s.ready_queue.is_empty())
            .unwrap_or(false)
    })
}

pub fn print_tasks() {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let guard = SCHEDULER.lock();
        if let Some(sched) = guard.as_ref() {
            serial_println!("--- NEXUS Task Table ---");
            for task in &sched.tasks {
                serial_println!("  PID {:<2} | {:<14} | {:?}", task.id, task.name, task.state);
            }
        }
    });
}

extern "C" fn task_trampoline() -> ! {
    x86_64::instructions::interrupts::enable();

    let (id, name, entry) = x86_64::instructions::interrupts::without_interrupts(|| {
        let guard = SCHEDULER.lock();
        let sched = guard.as_ref().expect("scheduler not initialized");
        let task = &sched.tasks[sched.current];
        (task.id, task.name, task.entry.expect("missing task entry"))
    });

    entry();

    serial_println!("[SCHED] Task #{} ({}) finished", id, name);
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut guard = SCHEDULER.lock();
        if let Some(sched) = guard.as_mut() {
            sched.tasks[id].state = TaskState::Finished;
        }
    });

    loop {
        yield_now();
        x86_64::instructions::hlt();
    }
}
