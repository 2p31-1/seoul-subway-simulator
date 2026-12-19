// 비교기가 실제 차이를 놓치지 않는지 확인한다. node --test scripts/port/coverage.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import {compare,digest,nativeDraws,packNative,passed,sha,slice,webDraws} from './coverage-scene.mjs'

const A='src/scene/a.ts',B='src/scene/b.ts',world=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]
const shape=(n,index)=>{const p=Float32Array.from({length:n*3},(_,i)=>i*.25+1);const ix=Uint32Array.from(index);return {attributes:{position:{size:3,data:p}},index:ix,hash:sha('position',p,ix)}}
const base=(key,rest)=>({key,material:{name:key,roughness:.5,side:'front',maps:{map:{colorSpace:'srgb'}},uniforms:{night:1}},world,order:0,layers:1,cast:true,receive:true,culled:true,kind:'mesh',range:null,visible:true,owner:A,geometryOwner:A,materialOwner:A,...rest})
// 정점 8개 가운데 앞뒤 2개씩과 인스턴스 4개 가운데 가운데 2개를 b가 넣었다.
const scene=()=>[
  base('ground',{shape:shape(8,[0,1,0, 2,3,4, 3,4,5, 6,7,6]),instances:null,spans:[[0,B],[2,A],[6,B]]}),
  base('steel',{shape:shape(3,[0,1,2]),instances:Float32Array.from({length:60},(_,i)=>i+.5),parts:[[0,A],[1,B],[3,A]]})
]
const trip=(draws,module)=>nativeDraws(packNative(draws,{id:'x'},module)).draws
const only=(web,native)=>compare(slice(web,B),native)[B]

test('같은 출력은 통과하고 모듈별 수가 맞는다',()=>{
  const r=compare(scene(),trip(scene(),A))
  assert.ok(Object.values(r).every(passed));assert.equal(r[A].exact,6);assert.equal(r[B].exact,6)
  const d=digest(scene());assert.deepEqual([d[A].vertices,d[A].triangles,d[A].instances,d[B].vertices,d[B].triangles],[4,2,2,4,2])
})
test('모듈 몫만 떼면 떨어진 구간이 이어지고 인덱스가 다시 매겨진다',()=>{
  const [g,s]=slice(scene(),B)
  assert.deepEqual([...g.shape.index],[0,1,0,2,3,2]);assert.equal(s.instances[0],15.5);assert.equal(s.instances.length,30)
  assert.ok(passed(only(scene(),trip(slice(scene(),B),B))))
})
for(const [name,change,expect] of [
  ['정점 하나',d=>{d[0].shape.attributes.position.data[0]+=.01},r=>r.off===1],
  ['끝자리 하나',d=>{const p=d[0].shape.attributes.position.data,i=new Uint32Array(p.buffer);i[0]++},r=>r.near===1&&passed(r)],
  ['인스턴스 값',d=>{d[1].instances[20]=-1},r=>r.off===1],
  ['인스턴스 부족',d=>{d[1].instances=d[1].instances.slice(0,15)},r=>r.missing===1],
  ['인스턴스의 도형',d=>{d[1].shape.hash='x'},r=>r.flags===1],
  ['남는 그리기',d=>{d.push({...d[1],key:'other'})},r=>r.extra===2],
  ['빠진 그리기',d=>{d.pop()},r=>r.missing===2],
  ['인덱스',d=>{d[0].shape.index[1]=0},r=>r.flags===1],
  ['그림자',d=>{d[0].cast=false},r=>r.flags===1],
  ['재질 값',d=>{d[0].material={...d[0].material,roughness:.6}},r=>r.flags===1],
  ['재질 이름',d=>{d[0].key='steel'},r=>r.flags===1],
  ['면 방향',d=>{d[0].material={...d[0].material,side:'double'}},r=>r.flags===1],
  ['그림의 색공간',d=>{d[0].material={...d[0].material,maps:{map:{colorSpace:'linear'}}}},r=>r.flags===1],
  ['없는 그림',d=>{d[0].material={...d[0].material,maps:{}}},r=>r.flags===1],
  ['셰이더 변수',d=>{d[0].material={...d[0].material,uniforms:{night:.5}}},r=>r.flags===1],
  ['NaN',d=>{d[1].instances[3]=NaN},r=>r.off===1]
])test('차이를 찾는다: '+name,()=>{
  const native=trip(slice(scene(),B),B);change(native)
  const r=only(scene(),native);assert.ok(expect(r),JSON.stringify(r));if(!name.startsWith('끝자리'))assert.ok(!passed(r))
})
test('남은 인스턴스를 찾는다',()=>{
  const native=trip(slice(scene(),B),B);native[1].instances=Float32Array.from([...native[1].instances,...native[1].instances])
  assert.ok(!passed(only(scene(),native)))
})
test('경로와 그라디언트 번호가 달라도 같은 그림이면 같다',()=>{
  const bytes=n=>{
    const json={geometry:[{id:1,attributes:{}}],instances:[],texture:[{id:1,image:1}],program:[],removed:{draw:[]},
      image:[{id:1,kind:'canvas',ops:[['#gradient',n,'linear',0,1],['#stop',n,0,'#fff'],['set','fillStyle',{gradient:n}],['#path',n+5,[['moveTo',1,2]]],['fill',{path:n+5}]]}],
      material:[{id:1,name:'a',maps:{map:1},uniforms:{}}],draw:[{id:1,geometry:1,material:1,object:1}]}
    const text=Buffer.from(JSON.stringify(json)),head=Buffer.alloc(16);head.write('SCN1');head.writeUInt32LE(text.length,4)
    return Buffer.concat([head,text,Buffer.alloc(16)])
  }
  const a=webDraws(bytes(3))[0].material,b=webDraws(bytes(40))[0].material
  assert.ok(a.maps.map.image.ops);assert.deepEqual(a,b)
})
test('인스턴스의 순서만 다르면 같고, 값이 하나라도 다르면 다르다',()=>{
  const shape={attributes:{position:{size:3,data:new Float32Array(9)}},index:null,hash:'s'},world=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]
  const draw=(rows,material={})=>({key:'m',shape,world,kind:'mesh',order:0,layers:1,cast:false,receive:false,culled:true,owner:'a',geometryOwner:'a',
    material,instances:Float32Array.from(rows.flatMap(v=>Array(15).fill(v)))})
  const run=(a,b,m)=>compare([draw(a,m)],[draw(b,m)]).a
  assert.equal(run([1,2,2,3],[3,2,1,2]).exact,4)
  const wrong=run([1,2,2,3],[3,2,1,4])
  assert.deepEqual([wrong.exact,wrong.off],[3,1])
  // 투명한 것은 순서가 그림을 바꾼다.
  assert.ok(run([1,2],[2,1],{transparent:true}).off)
})
test('이름 없는 웹 재질은 이름을 보지 않는다',()=>{
  const web=scene();web[0].material={...web[0].material,name:''}
  const native=trip(scene(),A);native[0].key='땅'
  assert.ok(Object.values(compare(web,native)).every(passed))
})
test('본 화면에 없는 것만 짝이 없어도 된다',()=>{
  const web=scene(),native=trip(scene(),A),spare=range=>({...native[1],key:'far',range})
  web.eye=[0,0,0]
  web.push({...web[1],key:'hill',shown:false})
  const run=n=>Object.values(compare(web,[...native.map(d=>({...d})),n]))
  const away=run(spare({center:[0,0,100],near:0,far:90}))
  assert.ok(away.every(passed));assert.equal(away.reduce((n,r)=>n+r.unseen,0),8)
  assert.ok(run({...spare(null),visible:false}).every(passed))
  assert.ok(!run(spare({center:[0,0,100],near:0,far:101})).every(passed))
  assert.ok(!run(spare({center:[0,0,100],near:100,far:null})).every(passed))
  // 100 m는 이력 구간(99~110 m) 안이다.
  assert.ok(run(spare({center:[0,0,100],near:0,far:110,hysteresis:.1})).every(passed))
  assert.ok(!run(spare({center:[0,0,100],near:0,far:115,hysteresis:.1})).every(passed))
  web.at(-1).shown=true
  assert.ok(!run(spare({center:[0,0,100],near:0,far:90})).every(passed))
})
test('그리는 구간 밖의 인덱스와 쓰지 않은 정점은 비교하지 않는다',()=>{
  const bytes=()=>{
    const position=new Float32Array(18).map((_,i)=>i),index=new Uint16Array([0,1,2,3,4,5])
    const json={geometry:[{id:1,range:[0,3],attributes:{position:{at:0,bytes:72,type:'f32',size:3}},index:{at:80,bytes:12,type:'u16',size:1}}],instances:[],texture:[],
      program:[],removed:{draw:[]},image:[],material:[{id:1,name:'a',maps:{},uniforms:{}}],draw:[{id:1,geometry:1,material:1,object:1,world,order:0}]}
    let text=Buffer.from(JSON.stringify(json));text=Buffer.concat([text,Buffer.alloc((text.length+15&~15)-text.length,' ')])
    const head=Buffer.alloc(16);head.write('SCN1');head.writeUInt32LE(text.length,4)
    return Buffer.concat([head,text,Buffer.from(position.buffer),Buffer.alloc(8),Buffer.from(index.buffer),Buffer.alloc(4)])
  }
  const own=(n,ix)=>{const p=new Float32Array(n*3).map((_,i)=>i),index=Uint32Array.from(ix);return [{key:'a',owner:A,world,order:0,instances:null,
    shape:{attributes:{position:{size:3,data:p}},index,hash:sha('position',p,index)}}]}
  const run=(n,ix)=>Object.values(compare(webDraws(bytes()),own(n,ix))).every(passed)
  assert.ok(run(3,[0,1,2]));assert.ok(run(6,[0,1,2]));assert.ok(!run(3,[0,2,1]));assert.ok(!run(6,[0,1,2,3,4,5]))
})
