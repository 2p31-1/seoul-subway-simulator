//! 앱이 화면에 없는 동안 GPU에 일을 보내지 않게 막는 문. iOS는 배경에서 보낸 일을 버리고, 그런 일이
//! 거듭되면 앱을 끝낸다. 장면을 만드는 스레드는 앱이 돌아올 때까지 여기서 기다린다.
use std::sync::{Condvar, Mutex, PoisonError};
use wgpu as g;

#[derive(Default)]
pub struct Gate {
    closed: Mutex<bool>,
    opened: Condvar,
}

impl Gate {
    /// 보내는 중인 일이 있으면 다 보낼 때까지 기다린다. 돌아온 뒤에는 새 일이 GPU에 가지 않는다.
    pub fn close(&self) {
        *self.closed.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }
    pub fn open(&self) {
        *self.closed.lock().unwrap_or_else(PoisonError::into_inner) = false;
        self.opened.notify_all();
    }
    pub fn submit(&self, queue: &g::Queue, encoder: g::CommandEncoder) {
        self.send(queue, [encoder.finish()]);
    }
    pub fn send(&self, queue: &g::Queue, work: impl IntoIterator<Item = g::CommandBuffer>) {
        self.pass(|| _ = queue.submit(work));
    }
    fn pass<T>(&self, work: impl FnOnce() -> T) -> T {
        let closed = self.closed.lock().unwrap_or_else(PoisonError::into_inner);
        let _open = self.opened.wait_while(closed, |closed| *closed).unwrap_or_else(PoisonError::into_inner);
        work()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc::channel, time::Duration};

    #[test]
    fn work_waits_until_the_gate_opens() {
        let gate = Gate::default();
        assert_eq!(gate.pass(|| 1), 1);
        gate.close();
        let (send, done) = channel();
        std::thread::scope(|s| {
            s.spawn(|| gate.pass(|| send.send(()).unwrap()));
            assert!(done.recv_timeout(Duration::from_millis(50)).is_err());
            gate.open();
            done.recv_timeout(Duration::from_secs(5)).unwrap();
        });
    }
}
