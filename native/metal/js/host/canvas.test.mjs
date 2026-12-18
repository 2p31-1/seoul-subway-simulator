// 이력을 줄여도 다시 만든 그림이 같은지, 끝없이 늘지 않는지 확인한다.
import test from 'node:test'
import assert from 'node:assert/strict'
globalThis.Path2D??=class{}
const {makeCanvas}=await import('./canvas.js')
const make=native=>{const c=makeCanvas(undefined,native);c.width=64;c.height=32;return [c,c.getContext('2d')]}

test('전체를 덮으면 앞선 명령을 버리고 상태는 남긴다',()=>{
  const [,x]=make()
  x.fillText('옛 글자',3,4);x.scale(2,2);x.font='12px Inter';x.fillStyle='#fff'
  x.fillRect(0,0,32,16);x.fillStyle='#123456';x.fillText('새 글자',1,2)
  assert.ok(!x.log.some(op=>op[1]==='옛 글자')&&x.ops.some(op=>op[1]==='옛 글자'))
  const at=n=>x.log.findIndex(op=>op[0]===n)
  assert.deepEqual(x.log[at('setTransform')],['setTransform',2,0,0,2,0,0])
  assert.deepEqual(x.log.find(op=>op[0]==='=font'),['=font','12px Inter'])
  assert.ok(at('setTransform')<at('fillRect')&&at('fillRect')<at('fillText'))
})
test('일부만 덮거나 비치거나 잘린 칠은 이력을 남긴다',()=>{
  for(const draw of [x=>x.fillRect(0,0,63,32),x=>{x.fillStyle='#fff8';x.fillRect(0,0,64,32)},x=>{x.globalAlpha=.5;x.fillRect(0,0,64,32)},
    x=>{x.beginPath();x.rect(0,0,9,9);x.clip();x.fillRect(0,0,64,32)},x=>{x.rotate(.1);x.fillRect(0,0,64,32)}]){
    const [,x]=make();x.fillText('남는다',1,1);draw(x)
    assert.ok(x.log.some(op=>op[1]==='남는다'))
  }
})
test('저장한 상태와 그라디언트를 다시 정의한다',()=>{
  const [,x]=make(),g=x.createLinearGradient(0,0,1,1)
  g.addColorStop(0,'#fff');x.fillStyle=g;x.save();x.translate(5,0);x.clearRect(-5,0,64,32);x.restore();x.fillRect(0,0,4,4)
  const names=x.log.map(op=>op[0])
  assert.ok(names.includes('#gradient')&&names.includes('#stop')&&names.indexOf('#gradient')<names.indexOf('=fillStyle'))
  assert.equal(names.filter(n=>n==='save').length,1);assert.equal(names.filter(n=>n==='restore').length,1)
  assert.equal(x.ops.filter(op=>op[0]==='#gradient').length>=1,true)
})
test('일부씩 고치는 화면은 화소 한 장으로 바꾼다',()=>{
  let reads=0
  const [,x]=make({read:(c,a,b,w,h)=>{reads++;return new Uint8ClampedArray(w*h*4)}})
  for(let i=0;i<70000;i++)x.fillRect(i%9,0,1,1)
  assert.ok(reads>=2&&x.log.length<=30001);assert.equal(x.log[0][0],'putImageData')
})
