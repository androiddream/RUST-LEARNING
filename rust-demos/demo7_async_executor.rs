// Demo 7：基础异步（简单自定义执行器）

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct SimpleWaker;

impl SimpleWaker {
    fn into_waker(self: Arc<Self>) -> Waker {
        unsafe { Waker::from_raw(std::task::RawWaker::new(Arc::into_raw(self) as *const (), &SimpleWaker::raw_waker_vtable())) }
    }

    fn raw_waker_vtable() -> std::task::RawWakerVTable {
        std::task::RawWakerVTable::new(
            |data: *const ()| {
                let arc = unsafe { Arc::<SimpleWaker>::from_raw(data as *const SimpleWaker) };
                let cloned = arc.clone();
                std::mem::forget(arc);
                std::task::RawWaker::new(Arc::into_raw(cloned) as *const (), &SimpleWaker::raw_waker_vtable())
            },
            |data| {
                let _ = unsafe { Arc::<SimpleWaker>::from_raw(data as *const SimpleWaker) };
            },
            |data| {
                let _ = unsafe { Arc::<SimpleWaker>::from_raw(data as *const SimpleWaker) };
            },
            |data| {
                let arc = unsafe { Arc::<SimpleWaker>::from_raw(data as *const SimpleWaker) };
                let cloned = arc.clone();
                std::mem::forget(arc);
                std::task::RawWaker::new(Arc::into_raw(cloned) as *const (), &SimpleWaker::raw_waker_vtable())
            },
        )
    }
}

struct TimerFuture {
    duration: Duration,
    shared_state: Arc<Mutex<bool>>,
}

impl TimerFuture {
    fn new(duration: Duration) -> Self {
        TimerFuture {
            duration,
            shared_state: Arc::new(Mutex::new(false)),
        }
    }
}

impl Future for TimerFuture {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        if *self.shared_state.lock().unwrap() {
            Poll::Ready("完成")
        } else {
            Poll::Pending
        }
    }
}

fn block_on<F: Future>(mut future: F) -> F::Output {
    let waker = Arc::new(SimpleWaker).into_waker();
    let mut cx = Context::from_waker(&waker);
    let mut future = unsafe { Pin::new_unchecked(&mut future) };
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn main() {
    println!("=== Demo 7: 异步基础执行器 ===");

    let timer = TimerFuture::new(Duration::from_secs(1));
    let shared = timer.shared_state.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        *shared.lock().unwrap() = true;
    });

    let result = block_on(timer);
    println!("Timer done: {}", result);
}
