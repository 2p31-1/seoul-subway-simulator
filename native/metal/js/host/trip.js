// 노선을 만든 departure()의 인자. 이식한 Rust 코드가 같은 인자로 같은 노선을 만든다.
// build.mjs가 network.ts의 departure를 이 기록을 남기는 함수로 감싼다.
export const trips=new WeakMap()
