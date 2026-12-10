//! Executors and `TimeUnit`. Converted mods run on the server thread, so work a mod hands to an executor runs there
//! too: queued, and run at the start of the next tick (or, when scheduled, once its delay has passed, in 50 ms
//! ticks). The order and timing match a single-threaded executor; real parallelism does not exist here.

use crate::class::JResult;
use crate::jdk::{Native, boolean, string};
use crate::rt::{ModState, Rt};
use crate::value::{Kind, Obj, Value};

const TICK_NANOS: i128 = 50_000_000;

pub struct Task {
    pub due: u64,
    pub callback: Obj,
    /// `Callable.call` (true) or `Runnable.run`.
    pub callable: bool,
    /// Repeats every this many ticks.
    pub period: Option<u64>,
    /// The future `submit` returned, completed when the task runs.
    pub future: Option<Obj>,
    pub mod_index: usize,
}

const UNITS: [(&str, i128); 7] = [("NANOSECONDS", 1), ("MICROSECONDS", 1_000), ("MILLISECONDS", 1_000_000), ("SECONDS", 1_000_000_000), ("MINUTES", 60_000_000_000), ("HOURS", 3_600_000_000_000), ("DAYS", 86_400_000_000_000)];

pub fn get_static(class: &str, field: &str) -> Option<Value> {
    if class != "java/util/concurrent/TimeUnit" {
        return None;
    }
    let (name, nanos) = UNITS.iter().find(|(name, _)| *name == field)?;
    Some(Value::of(Obj::new(Kind::TimeUnit(name, *nanos))))
}

fn unit_of(rt: &Rt<'_>, value: &Value) -> JResult<(&'static str, i128)> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::TimeUnit(name, nanos) => Ok((name, *nanos)),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a TimeUnit".to_owned()))),
    }
}

fn ticks(nanos: i128) -> u64 {
    u64::try_from((nanos + TICK_NANOS - 1) / TICK_NANOS).unwrap_or(0)
}

pub(crate) fn executor() -> Value {
    Value::of(Obj::new(Kind::Opaque("java/util/concurrent/ScheduledThreadPoolExecutor".to_owned())))
}

fn queue(rt: &mut Rt<'_>, callback: &Value, delay: u64, period: Option<u64>, future: bool) -> JResult<Value> {
    let callback = callback.r().ok_or_else(|| rt.null_pointer())?;
    let callable = rt.instance_of(&Some(callback.clone()), "java/util/concurrent/Callable") && !rt.instance_of(&Some(callback.clone()), "java/lang/Runnable");
    let future = future.then(|| Obj::new(Kind::Future(None)));
    let due = rt.state.ticks + delay.max(1);
    let mod_index = rt.state.current;
    rt.state.tasks.push(Task { due, callback, callable, period, future: future.clone(), mod_index });
    Ok(future.map_or(Value::Void, Value::of))
}

/// Runs the tasks that are due, at the start of a tick. Errors are returned for the log, as the executor's
/// uncaught-exception handling would report them.
pub fn run_due(state: &mut ModState, host: &mut dyn crate::Host) -> Vec<String> {
    state.ticks += 1;
    let now = state.ticks;
    let due: Vec<Task> = {
        let (due, waiting): (Vec<Task>, Vec<Task>) = std::mem::take(&mut state.tasks).into_iter().partition(|task| task.due <= now);
        state.tasks = waiting;
        due
    };
    let mut errors = Vec::new();
    for task in due {
        state.current = task.mod_index;
        let mut rt = Rt::new(state, host);
        let result = if task.callable {
            rt.call_functional(&task.callback, "call", "()Ljava/lang/Object;", &[])
        } else {
            rt.call_functional(&task.callback, "run", "()V", &[]).map(|_| Value::null())
        };
        match result {
            Ok(value) => {
                if let Some(future) = &task.future {
                    future.replace(Kind::Future(Some(value)));
                }
            }
            Err(thrown) => {
                let id = rt.state.mods.get(task.mod_index).map_or("?", |def| def.id);
                errors.push(format!("{id} failed in a task it scheduled: {}", rt.describe(&thrown)));
            }
        }
        if let Some(period) = task.period {
            state.tasks.push(Task { due: now + period.max(1), ..task });
        }
    }
    errors
}

pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        ("java/util/concurrent/TimeUnit", "toNanos") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1) as i64)),
        ("java/util/concurrent/TimeUnit", "toMicros") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1 / 1_000) as i64)),
        ("java/util/concurrent/TimeUnit", "toMillis") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1 / 1_000_000) as i64)),
        ("java/util/concurrent/TimeUnit", "toSeconds") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1 / 1_000_000_000) as i64)),
        ("java/util/concurrent/TimeUnit", "toMinutes") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1 / 60_000_000_000) as i64)),
        ("java/util/concurrent/TimeUnit", "toHours") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1 / 3_600_000_000_000) as i64)),
        ("java/util/concurrent/TimeUnit", "toDays") => |rt, _, args| Ok(Value::J((i128::from(args[1].j()) * unit_of(rt, &args[0])?.1 / 86_400_000_000_000) as i64)),
        ("java/util/concurrent/TimeUnit", "convert") => |rt, descriptor, args| {
            let target = unit_of(rt, &args[0])?.1;
            if descriptor.starts_with("(Ljava/time/Duration;)") {
                let nanos = match args[1].r() {
                    Some(obj) => match &*obj.borrow() {
                        Kind::Duration(nanos) => *nanos,
                        _ => 0,
                    },
                    None => return Err(rt.null_pointer()),
                };
                return Ok(Value::J((nanos / target) as i64));
            }
            let source = unit_of(rt, &args[2])?.1;
            Ok(Value::J((i128::from(args[1].j()) * source / target) as i64))
        },
        ("java/util/concurrent/TimeUnit", "name" | "toString") => |rt, _, args| Ok(string(unit_of(rt, &args[0])?.0)),
        ("java/util/concurrent/TimeUnit", "ordinal") => |rt, _, args| {
            let name = unit_of(rt, &args[0])?.0;
            Ok(Value::I(UNITS.iter().position(|(unit, _)| *unit == name).unwrap_or(0) as i32))
        },
        ("java/util/concurrent/TimeUnit", "values") => |_, _, _| Ok(Value::of(Obj::new(Kind::Array(crate::value::Array::Ref("java/util/concurrent/TimeUnit".to_owned(), UNITS.iter().map(|(name, nanos)| Some(Obj::new(Kind::TimeUnit(name, *nanos)))).collect()))))),
        // A server-thread sleep would stall the game: the converted mod gets an immediate return instead.
        ("java/util/concurrent/TimeUnit", "sleep") => |_, _, _| Ok(Value::Void),
        ("java/util/concurrent/Executors", "newFixedThreadPool" | "newCachedThreadPool" | "newSingleThreadExecutor" | "newScheduledThreadPool" | "newSingleThreadScheduledExecutor" | "newWorkStealingPool" | "newVirtualThreadPerTaskExecutor" | "newThreadPerTaskExecutor" | "unconfigurableExecutorService" | "unconfigurableScheduledExecutorService") => |_, _, _| Ok(executor()),
        ("java/util/concurrent/Executors", "defaultThreadFactory") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/util/concurrent/ThreadFactory".to_owned())))),
        ("java/util/concurrent/ForkJoinPool", "commonPool") => |_, _, _| Ok(executor()),
        (_, "<init>") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Opaque("java/util/concurrent/ScheduledThreadPoolExecutor".to_owned()));
            }
            Ok(Value::Void)
        },
        (_, "execute") => |rt, _, args| queue(rt, &args[1], 0, None, false),
        (_, "submit") => |rt, _, args| queue(rt, &args[1], 0, None, true),
        (_, "schedule") => |rt, _, args| {
            let delay = i128::from(args[2].j()) * unit_of(rt, &args[3])?.1;
            queue(rt, &args[1], ticks(delay), None, true)
        },
        (_, "scheduleAtFixedRate" | "scheduleWithFixedDelay") => |rt, _, args| {
            let unit = unit_of(rt, &args[4])?.1;
            let initial = ticks(i128::from(args[2].j()) * unit);
            let period = ticks(i128::from(args[3].j()) * unit);
            queue(rt, &args[1], initial, Some(period), true)
        },
        (_, "invokeAll") => |rt, _, args| {
            let tasks = crate::inherit::elements(rt, &args[1])?;
            let mut futures = Vec::new();
            for task in tasks {
                futures.push(queue(rt, &task, 0, None, true)?);
            }
            Ok(crate::jdk::new_list(futures))
        },
        (_, "shutdown" | "setThreadFactory" | "setRejectedExecutionHandler" | "allowCoreThreadTimeOut" | "setCorePoolSize" | "setMaximumPoolSize" | "setKeepAliveTime" | "close" | "setRemoveOnCancelPolicy" | "setExecuteExistingDelayedTasksAfterShutdownPolicy" | "setContinueExistingPeriodicTasksAfterShutdownPolicy") => |_, _, _| Ok(Value::Void),
        (_, "prestartAllCoreThreads") => |_, _, _| Ok(Value::I(0)),
        (_, "shutdownNow") => |_, _, _| Ok(crate::jdk::new_list(Vec::new())),
        (_, "isShutdown" | "isTerminated" | "awaitTermination") => |_, _, _| Ok(boolean(true)),
        (_, "getQueue") => |_, _, _| Ok(crate::jdk::new_list(Vec::new())),
        (_, "getActiveCount" | "getPoolSize") => |_, _, _| Ok(Value::I(0)),
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}
