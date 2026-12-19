// 변경분 묶음을 형식 문서대로 누적한 상태가 같은 순간의 전체 묶음과 같은지 확인한다.
//   node --test native/metal/js/host/replay.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {bundle} from './build.mjs'
import {load} from './node.mjs'

const kinds=['geometry','instances','image','texture','target','probe','material','draw']
function parse(buffer){
  const b=Buffer.from(buffer),n=b.readUInt32LE(4),json=JSON.parse(b.toString('utf8',16,16+n)),start=16+n+15&~15
  assert.equal(b.toString('latin1',0,4),'SCN1');assert.equal(b.length,start+b.readUInt32LE(8))
  // 배열 참조를 바이트로 바꾼다.
  const open=v=>{
    if(Array.isArray(v))return v.map(open)
    if(!v||typeof v!=='object')return v
    if('at' in v&&'bytes' in v){assert.equal(v.at%16,0);const {at,...rest}=v;return {...rest,data:b.subarray(start+at,start+at+v.bytes)}}
    return Object.fromEntries(Object.entries(v).map(([k,x])=>[k,open(x)]))
  }
  return {...json,...Object.fromEntries([...kinds,'pass','moves'].map(k=>[k,open(json[k])])),bytes:b.length}
}
class Mirror{
  constructor(){for(const k of kinds)this[k]=new Map();this.lists=new Map();this.faces=new Map()}
  apply(p,probes=true){
    for(const k of kinds)for(const r of p[k]){
      if(k==='image'&&r.kind==='canvas')assert.ok(!r.reset||r.ops.length,'빈 캔버스 '+r.id+' '+r.width+'x'+r.height)
      if(k==='instances'&&r.ranges){
        const old=this.instances.get(r.id),next={...r}
        assert.ok(old,'처음 보는 인스턴스의 부분 갱신 '+r.id)
        for(const name of ['matrix','color']){
          if(!r[name])continue
          const ranges=r.ranges[name]
          assert.equal(r.capacity,old.capacity)
          if(!ranges){
            const data=Buffer.from(old[name].data);assert.ok(r[name].data.length<=data.length)
            r[name].data.copy(data);next[name]={...old[name],data};continue
          }
          const data=Buffer.alloc(Math.max(old[name].data.length,r.capacity*r[name].size*4));old[name].data.copy(data);let at=0
          for(const [start,count] of ranges){r[name].data.copy(data,start*4,at,at+count*4);at+=count*4;assert.ok((start+count)*4<=data.length)}
          assert.equal(at,r[name].data.length)
          next[name]={...old[name],data}
        }
        this.instances.set(r.id,next)
      }else this[k].set(r.id,r)
    }
    if(p.moves){
      const ids=new Uint32Array(p.moves.ids.data.buffer.slice(p.moves.ids.data.byteOffset,p.moves.ids.data.byteOffset+p.moves.ids.bytes))
      ids.forEach((id,i)=>{
        const d=this.draw.get(id);assert.ok(d,'없는 draw의 이동 '+id)
        this.draw.set(id,{...d,world:Array.from({length:16},(_,j)=>p.moves.world.data.readDoubleLE((i*16+j)*8))})
      })
    }
    for(const k of kinds)for(const id of p.removed[k])assert.ok(this[k].delete(id),'없는 '+k+' 삭제 '+id)
    this.passes=p.pass.map(q=>{
      const key=q.name+(q.target?.face??'')+(q.target?.id??'')
      if(q.draws)this.lists.set(key,Array.from({length:q.draws.bytes/4},(_,i)=>q.draws.data.readUInt32LE(i*4)))
      assert.ok(this.lists.has(key),'목록 없음 '+key)
      return {...q,draws:this.lists.get(key)}
    })
    for(const q of this.passes)if(q.target?.face!==undefined&&q.name==='probe'){
      if(!this.faces.has(q.target.id))this.faces.set(q.target.id,new Set())
      this.faces.get(q.target.id).add(q.target.face)
    }
    if(probes)for(const q of this.passes)if(q.name==='main'&&q.environment!==null)this.lit(q.environment)
    for(const q of this.passes)if(q.name==='main')for(const id of q.draws)this.check(id)
  }
  // 환경맵은 받은 자료만으로 만들 수 있어야 한다. 큐브 프로브는 여섯 면을 모두 그린 적이 있어야 한다.
  lit(id){
    const p=this.probe.get(id);assert.ok(p,'probe '+id)
    if(p.kind==='equirect')assert.ok(this.image.has(p.image),'probe image')
    if(p.kind==='cube')assert.equal(this.faces.get(p.target)?.size,6,'그리지 않은 프로브 '+id)
    if(p.kind==='blend'){this.lit(p.base);this.lit(p.station)}
  }
  // 그리는 데 필요한 레코드가 모두 있어야 한다.
  check(id){
    const d=this.draw.get(id);assert.ok(d,'draw '+id)
    assert.ok(this.geometry.has(d.geometry),'geometry '+d.name)
    if(d.instances!==null)assert.ok(this.instances.has(d.instances),'instances '+d.name)
    const m=this.material.get(d.material);assert.ok(m,'material '+d.name)
    const tex=t=>{const x=this.texture.get(t);assert.ok(x,'texture '+m.name+' '+t);assert.ok(this.image.has(x.image),'image '+m.name)}
    Object.values(m.maps).forEach(tex)
    for(const u of Object.values(m.uniforms))if(u?.texture)tex(u.texture)
  }
}
const same=(a,b,where)=>{
  const plain=({version,...r})=>JSON.stringify(r,(k,v)=>k==='data'||k==='bytes'?undefined:v)
  const x=plain(a),y=plain(b)
  if(x!==y)assert.deepEqual(JSON.parse(x),JSON.parse(y),where)
}
const arrays=(a,b,where)=>{
  if(a===null||b===null)return assert.equal(a,b,where)
  if(typeof a!=='object')return
  if(a.data)return assert.ok(a.data.equals(b.data),where)
  for(const k in a)arrays(a[k],b[k],where+'.'+k)
}
function compare(mirror,full,label){
  const fresh=new Mirror();fresh.apply(full,false)
  const main=m=>m.passes.find(p=>p.name==='main')
  const name=m=>id=>{const d=m.draw.get(id);return d.object+'/'+d.material+'/'+d.range}
  assert.deepEqual(main(mirror).draws.map(name(mirror)),main(fresh).draws.map(name(fresh)),label+' 그릴 목록')
  const byName=new Map(main(mirror).draws.map(id=>[name(mirror)(id),mirror.draw.get(id)]))
  for(const id of main(fresh).draws){
    const b=fresh.draw.get(id),a=byName.get(name(fresh)(id)),where=label+' '+b.name
    same({...a,id:0},{...b,id:0},where+' draw')
    for(const [kind,key] of [['geometry',b.geometry],['instances',b.instances],['material',b.material]]){
      if(key===null)continue
      const x=mirror[kind].get(key),y=fresh[kind].get(key)
      const {ranges:_,...p}=x,{ranges:__,...q}=y
      // 배열은 쓰는 개수까지만 같으면 된다.
      if(kind==='instances'){
        assert.equal(p.count,q.count,where);assert.deepEqual(p.sphere,q.sphere,where+' sphere')
        for(const name of ['matrix','color'])if(q[name]){
          const n=q.count*q[name].size*4
          assert.ok(p[name].data.length>=n&&p[name].data.subarray(0,n).equals(q[name].data.subarray(0,n)),where+' '+name)
        }
        arrays(p.morph,q.morph,where+' morph');continue
      }
      same(p,q,where+' '+kind);if(kind!=='material')arrays(p,q,where+' '+kind)
    }
    const m=fresh.material.get(b.material)
    for(const t of [...Object.values(m.maps),...Object.values(m.uniforms).map(u=>u?.texture).filter(Boolean)]){
      const x=mirror.texture.get(t),y=fresh.texture.get(t)
      same(x,y,where+' texture')
      const i=mirror.image.get(x.image),j=fresh.image.get(y.image)
      assert.deepEqual([i.kind,i.width,i.height,i.path],[j.kind,j.width,j.height,j.path],where+' image')
      if(i.kind==='data')arrays(i.pixels,j.pixels,where+' pixels')
    }
  }
}

const file=path.join(fs.mkdtempSync(path.join(os.tmpdir(),'scene-host-')),'host.js')
await bundle(file)
const source=fs.readFileSync(file,'utf8')
const trips=[
  {route:'K3',station:'옥수',view:'cab'},
  {route:'K5',station:'광화문',view:'front'},
  {route:'K7',station:'자양',view:'drone',weather:'rain',time:'18:00'}
]
for(const trip of trips)test(trip.route+' '+trip.station,async()=>{
  const box=load(source)
  box.pose=JSON.stringify({...trip,date:'2026-03-20'})
  await box.evaluate('host.open(JSON.parse(pose))')
  assert.equal(box.evaluate('host.error'),null)
  const mirror=new Mirror(),sizes=[]
  mirror.apply(parse(box.evaluate('host.take()')))
  for(let i=1;i<=240;i++){
    if(i===80)box.evaluate("host.world.switchTo('passenger')")
    if(i===120)box.evaluate("host.prefs.weather='snow';host.world.updateSettings()")
    if(i===160)box.evaluate("host.world.switchTo('drone')")
    if(i===200)box.evaluate("host.world.switchTo('cab')")
    if(i%10===0)await new Promise(r=>setTimeout(r,5))
    const p=parse(box.evaluate('host.sim.position+=9;host.sim.speed=20;host.sim.elapsed+=.45;host.frame(0)'))
    sizes.push(p.bytes);mirror.apply(p)
    if(i%40===0||i===81||i===121||i===161||i===201)compare(mirror,parse(box.evaluate('host.snapshot()')),trip.route+' '+i)
  }
  // 처음부터 다시 받아도 같은 화면이어야 하고, 그 뒤의 변경분이 이어져야 한다.
  const again=new Mirror(),full=parse(box.evaluate('host.resync()'))
  assert.ok(full.full);again.apply(full)
  for(let i=0;i<20;i++)again.apply(parse(box.evaluate('host.sim.position+=9;host.frame(0)')))
  compare(again,parse(box.evaluate('host.snapshot()')),trip.route+' 다시 받기')
  sizes.sort((a,b)=>a-b)
  console.log(trip.route,'묶음 KB 중앙',Math.round(sizes[120]/1e3),'p95',Math.round(sizes[228]/1e3),'최대',Math.round(sizes.at(-1)/1e3))
  assert.deepEqual([...box.evaluate('host.errors')],[])
})

test('이식한 부분은 모든 패스에서 빠지고 나머지는 그대로다',async()=>{
  const box=load(source)
  box.pose=JSON.stringify({route:'K3',station:'옥수',view:'cab',date:'2026-03-20'})
  await box.evaluate('host.open(JSON.parse(pose))')
  assert.equal(box.evaluate('host.error'),null)
  // 그린 물체를 웹 장면에서 되짚어 선로 칸에 든 것과 아닌 것으로 나눈다.
  box.evaluate(`globalThis.inTrack=()=>{const ids=[];for(const b of host.world.track.values())b.group.traverse(o=>ids.push(o.id));return ids}`)
  const objects=m=>new Map(m.passes.map(p=>[p.name+(p.target?.viewport??''),p.draws.map(id=>m.draw.get(id).object)]))
  const before=new Mirror(),first=parse(box.evaluate('host.resync(now=1e6)'))
  assert.equal(first.native,null)
  before.apply(first)
  const track=new Set(box.evaluate('inTrack()'))
  assert.throws(()=>box.evaluate("host.replace(['없는 부분'])"))
  box.evaluate("host.replace(['track'])")
  const after=new Mirror(),p=parse(box.evaluate('host.resync(now=1e6)'))
  after.apply(p)
  const a=objects(before),b=objects(after)
  assert.deepEqual([...b.keys()],[...a.keys()]);assert.ok(b.size>2)
  let gone=0
  for(const [name,list] of a){
    const rest=list.filter(id=>!track.has(id))
    gone+=list.length-rest.length
    assert.deepEqual(b.get(name),rest,name)
  }
  assert.ok(gone>200,'빠진 그리기 '+gone)
  assert.deepEqual(p.native.modules,['track'])
  assert.deepEqual(p.native.track,[...box.evaluate('[...host.world.track.keys()]')])
  const {key,index,dir,booking,vehicle}=p.native.trip
  assert.deepEqual({key,dir,booking,vehicle},{key:'K3',dir:1,booking:null,vehicle:'312025'})
  assert.ok(index>=0&&index===box.evaluate('host.pose.from.index'))
  assert.ok(Object.values(p.native.signal).every(v=>v!==undefined)&&p.native.signal.last>p.native.signal.current)
  // 칸이 바뀌면 번호가 따라오고, 노선은 다시 싣지 않는다.
  const next=parse(box.evaluate('host.sim.position+=120;host.frame(0)'))
  after.apply(next)
  assert.equal(next.native.trip,null)
  assert.deepEqual(next.native.track.toSorted((x,y)=>x-y),p.native.track.map(i=>i+2).toSorted((x,y)=>x-y))
  // 되돌리면 처음과 같다.
  box.evaluate("host.sim.position-=120;host.replace([]);host.render(now=1e6)")
  const again=parse(box.evaluate('host.resync(now=1e6)'))
  assert.equal(again.native,null)
  const back=new Mirror();back.apply(again)
  assert.equal(back.passes.find(q=>q.name==='main').draws.length,before.passes.find(q=>q.name==='main').draws.length)
})

test('다시 받은 뒤에 만든 역 반사 프로브도 전해진다',async()=>{
  const box=load(source)
  box.pose=JSON.stringify({route:'K5',station:'광화문',view:'cab',date:'2026-03-20'})
  await box.evaluate('host.open(JSON.parse(pose))')
  const mirror=new Mirror()
  mirror.apply(parse(box.evaluate('host.take()')))
  const again=new Mirror();again.apply(parse(box.evaluate('host.resync()')))
  const old=new Set(again.probe.keys())
  // 다음 역까지 달리면 프로브를 새로 찍는다. lit()이 환경맵의 자료를 모두 확인한다.
  for(let i=0;i<160;i++)again.apply(parse(box.evaluate('host.sim.position+=10;host.sim.elapsed+=.5;host.frame(0)')))
  assert.ok([...again.probe.values()].some(p=>p.kind==='cube'&&!old.has(p.id)),'새 프로브 없음')
})
