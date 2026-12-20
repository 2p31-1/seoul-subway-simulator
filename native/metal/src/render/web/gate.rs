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
    /// 문이 열려 있을 때까지 기다린다. 오래 걸리는 셰이더 컴파일의 앞에 쓴다. 문을 잡고 있지 않으므로
    /// 그동안 앱이 화면을 떠나도 [`Gate::close`]가 기다리지 않는다.
    pub fn wait(&self) {
        self.pass(|| ());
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
    fn a_long_wait_does_not_hold_the_gate() {
        let gate = Gate::default();
        gate.wait();
        gate.close();
        let (send, done) = channel();
        std::thread::scope(|s| {
            s.spawn(|| (gate.wait(), gate.close(), gate.open(), send.send(()).unwrap()));
            assert!(done.recv_timeout(Duration::from_millis(50)).is_err());
            gate.open();
            done.recv_timeout(Duration::from_secs(5)).unwrap();
        });
    }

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
