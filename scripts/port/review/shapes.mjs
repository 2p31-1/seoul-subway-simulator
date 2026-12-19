// 한 칸의 그리기 버퍼 전체를 요약값으로 기록한다.
// PORT_MATH_WASM=… node scripts/port/review/shapes.mjs <폴더> [묶음…]
import './math.mjs'
import fs from 'node:fs'
import path from 'node:path'
// 캔버스의 픽셀은 보지 않으므로 모든 호출을 받아 주는 빈 문서로 충분하다.
const context=new Proxy({},{get:(o,k)=>k in o?o[k]:k==='measureText'?()=>({width:10}):k==='getImageData'||k==='createImageData'?(...a)=>({data:new Uint8ClampedArray(4*a.at(-2)*a.at(-1))}):()=>context,set:(o,k,v)=>{o[k]=v;return true}})
globalThis.Path2D??=class{}
globalThis.document??={createElement:()=>({width:0,height:0,style:{},getContext:()=>context}),createElementNS:()=>({style:{},addEventListener(){},removeEventListener(){}})}
const T=await import('three')
const {Batch}=await import('../../../src/scene/geometry.ts')
const {Surfaces}=await import('../../../src/scene/materials.ts')
const out=process.argv[2],only=process.argv.slice(3)
process.argv.splice(3,99,'none')
const {courses}=await import('./track.mjs')

// 32비트 낱말의 FNV-1a 두 벌. -0은 0으로 본다.
class Hash{
  a=0x811c9dc5;b=0x1234567
  add(words){
    let {a,b}=this
    for(let i=0;i<words.length;i++){
      let w=words[i];if(w===0x80000000)w=0
      a=Math.imul(a^w,16777619);b=Math.imul(b^w,0x5bd1e995);b^=b>>>15
    }
    this.a=a;this.b=b
  }
  get text(){return (this.a>>>0).toString(16).padStart(8,'0')+(this.b>>>0).toString(16).padStart(8,'0')}
}
const words=list=>{const f=Float32Array.from(list);return new Uint32Array(f.buffer)}
const meshes=new WeakMap()
function geometry(g){
  const old=meshes.get(g);if(old)return old
  const h=new Hash(),{position:p,normal:n,uv,color:c}=g.attributes
  const row=new Float32Array(11),bits=new Uint32Array(row.buffer)
  for(let i=0;i<p.count;i++){
    row.set([p.getX(i),p.getY(i),p.getZ(i),n?n.getX(i):0,n?n.getY(i):0,n?n.getZ(i):0,uv?uv.getX(i):0,uv?uv.getY(i):0,c?c.getX(i):1,c?c.getY(i):1,c?c.getZ(i):1])
    h.add(bits)
  }
  if(g.index)h.add(Uint32Array.from(g.index.array))
  const text=p.count+'/'+(g.index?.count??0)+'/'+h.text
  meshes.set(g,text)
  return text
}
export function digest(group){
  const rows=[]
  const visit=(o,lod)=>{
    if(o.isLOD){
      const [near,far]=o.levels
      visit(near.object,[o.position.toArray(),far.distance,far.hysteresis]);return
    }
    if(o.isMesh&&!(o.isInstancedMesh&&!o.count)){
      const h=new Hash(),n=o.isInstancedMesh?o.count:0
      for(let i=0;i<n;i++){
        const m=o.instanceMatrix.array,k=i*16
        const c=o.instanceColor?o.instanceColor.array.subarray(i*3,i*3+3):[1,1,1]
        h.add(words([m[k],m[k+1],m[k+2],m[k+4],m[k+5],m[k+6],m[k+8],m[k+9],m[k+10],m[k+12],m[k+13],m[k+14],...c]))
      }
      rows.push([o.material.name,geometry(o.geometry),n,h.text,(o.castShadow?1:0)+(o.receiveShadow?2:0),lod?lod[1]:0,...lod?words(lod[0]):[]].join(' '))
    }
    for(const child of o.children)visit(child,lod)
  }
  visit(group)
  return rows.sort()
}
// 그림 파일은 빈 텍스처로 대신하고 재질만 웹의 순서대로 만든다.
const {HDRLoader}=await import('three/addons/loaders/HDRLoader.js')
T.TextureLoader.prototype.loadAsync=async()=>new T.Texture()
T.TextureLoader.prototype.load=()=>new T.Texture()
HDRLoader.prototype.loadAsync=async()=>new T.DataTexture(new Float32Array(4),1,1)
const kit=new Surfaces()
await kit.load(()=>{})
// 나무는 건물 텍스처와 함께 나중에 들어온다. 심는 쪽도 시험하도록 미리 둔다.
kit.set('Seoul foliage',new T.MeshStandardMaterial())
const grid=(c,feature=[],n=8)=>{
  const set=new Set()
  for(let i=0;i<n;i++)set.add(Math.floor(c.length*(i+.4)/n/60)*60)
  for(const d of feature)set.add(Math.floor(d/60)*60)
  return [...set].filter(a=>a>=-180&&a<c.length+180).sort((a,b)=>a-b)
}
const chunk=(c,fill)=>{const b=new Batch(c,kit,'');fill(b);return digest(b.finish().group)}
const sway=d=>1.4*Math.sin(d*.013)
const sets={
  async basic(){
    const t=await import('../../../src/scene/turnout.ts'),g=await import('../../../src/scene/guideway.ts')
    const m=await import('../../../src/scene/buffer-stop-model.ts'),s=await import('../../../src/scene/buffer-stop.ts'),l=await import('../../../src/scene/ballast.ts')
    return c=>grid(c).map(a=>[a,...chunk(c,b=>{
      const z=a+60
      t.junction(b,a+3,a+131,()=>0,d=>4.15*Math.min(1,Math.max(0,(d-a-3)/110)))
      g.tyreGuide(b,a,z,sway);g.linearMotor(b,a,z,sway)
      m.endOfTrack(b,s.bufferSite(c)??{face:a+30,dir:c.dir},4.2)
      l.trackBed(b,a,z,sway,true,1);l.trackBed(b,a+.3,z,d=>5+sway(d),false,.54)
      for(let d=a;d<z;d+=.625)l.lineOneSleeper(b,d,0,d<a+20?1.2:0,.751)
    })])
  },
  async flyover(){
    const m=await import('../../../src/scene/yongsan-flyover.ts'),y=await import('../../../src/scene/yongsan-tracks.ts')
    return c=>{
      const hub=y.yongsanTracks(c);if(!hub)return []
      const list=[];for(let a=Math.floor(hub.from/60)*60;a<hub.to;a+=60)list.push(a)
      return list.map(a=>[a,...chunk(c,b=>m.yongsanFlyover(b,a,a+60))])
    }
  },
  async tunnel(){
    const m=await import('../../../src/scene/seoul-tunnel.ts'),t=await import('../../../src/scene/mountain-tunnel.ts'),w=await import('../../../src/scene/way.ts')
    return c=>{
      const points=[...m.saetgangCuts(c),...m.earlyBores(c).flatMap(p=>[p.a+5,p.z-5]),...c.track.zones.map(z=>z[0]+61)]
      return grid(c,points,12).map(a=>[a,...chunk(c,b=>{
        if(c.line.code.startsWith('K')&&c.tunnel(a+30))m.seoulTunnel(b,a,a+60,w.isTube(c,a+30))
        t.mountainLining(b,a,a+60,d=>w.gapAt(c,d))
        for(const d of m.saetgangCuts(c))if(d>=a&&d<a+60)m.saetgangPortal(b,d)
        if(a%360===0)m.borePortal(b,a+10)
      })])
    }
  },
  async wires(){
    const m=await import('../../../src/scene/catenary.ts'),r=await import('../../../src/scene/rigid-ocs.ts')
    return c=>!c.line.train.wire?[]:grid(c,[...c.track.zones.map(z=>z[0]),...c.stations.map(s=>s.d)]).map(a=>[a,...chunk(c,b=>{
      m.aerial(b,a,a+60,()=>0);m.aerial(b,a+1.7,a+60,()=>4.15)
      m.supports(a,a+60,d=>m.support(b,d,[0,4.15],-2.4,6.55))
      r.rigidOcs(b,a,a+60,()=>0,5.86);r.rigidOcs(b,a,a+60,()=>4.15,5.86)
      r.tunnelOcs(b,a,a+60,()=>0,5.86,()=>5.86)
    })])
  },
  async track(){
    const w=await import('../../../src/scene/way.ts')
    return c=>grid(c,[-90,c.length+90,...c.track.zones.map(z=>z[0]),...c.stations.flatMap(s=>[s.d-s.half-30,s.d,s.d+s.half+30])],30)
      .map(a=>[a,...digest(w.trackSection(c,kit,a,a+60).group)])
  },
  // track의 고른 표본이 놓치는 칸. 노선의 양 끝과 순환선 이음매, 교량·상판·방음벽·터널 구조가 바뀌는 곳,
  // 옆선이 붙거나 떨어지는 곳이다. 60 m 경계에 맞지 않는 짧고 긴 칸도 넣는다.
  async edges(){
    const w=await import('../../../src/scene/way.ts'),br=await import('../../../src/scene/bridges.ts'),y=await import('../../../src/scene/yongsan-tracks.ts')
    const t=await import('../../../src/scene/seoul-tunnel.ts'),r=await import('../../../src/scene/rail-ground.ts'),v=await import('../../../src/scene/verge.ts')
    const {seongsuCell,yardCell}=await import('../../../src/seoul/seongsu.ts')
    return c=>{
      const at=[1,c.length-1,...br.spans(c).flatMap(p=>[p.a,p.z]),...r.railDecks(c).flatMap(p=>[p.a,p.z]),...t.earlyBores(c).flatMap(p=>[p.a,p.z,p.from,p.to]),
        ...t.saetgangCuts(c),...v.routeBarriers(c).flatMap(p=>[p.first,p.last])]
      const hub=y.yongsanTracks(c);if(hub)at.push(hub.from,hub.to)
      if(c.track.han)at.push(...['north','south','yongsan','noryangjin'].map(k=>c.track.han[k]))
      for(const j of [seongsuCell(c,0,c.length),yardCell(c,-500,c.length+500)])if(j)at.push(j.start,j.end)
      let side=0
      for(let d=0;d<c.length;d+=20){const s=Math.abs(w.sidingAt(c,d))>.01?1:0;if(s!==side)at.push(d);side=s}
      const seen=new Set(grid(c,[-90,c.length+90,...c.track.zones.map(z=>z[0]),...c.stations.flatMap(s=>[s.d-s.half-30,s.d,s.d+s.half+30])],30))
      const cells=grid(c,at.filter(Number.isFinite),0).filter(a=>!seen.has(a))
      // 한 노선에 많으면 고르게 솎는다.
      const step=Math.max(1,cells.length/40),list=[];for(let i=0;i<cells.length;i+=step)list.push(cells[Math.floor(i)])
      return [...list.map(a=>[a,60]),[-37.5,60],[c.length-31.25,60],[c.length/3+.125,17.5],[c.length*.61+.3,143.7]]
        .map(([a,l])=>[a,l,...digest(w.trackSection(c,kit,a,a+l).group)])
    }
  },
  // 지형을 아는 칸. 갱구의 비탈과 관목, 노반 옆 둑이 땅 높이를 따른다. 실제 지형 대신 같은 식을 양쪽에서 쓴다.
  async land(){
    const w=await import('../../../src/scene/way.ts'),{vergeLand}=await import('../../../src/scene/verge.ts')
    const land={ground:(x,z)=>14+17*Math.sin(x*.004)*Math.cos(z*.0053),plantingClear:(x,z,w)=>Math.abs(x*.13+z*.31)%61>w*.5,
      railPierClear:(x,z)=>(Math.abs(Math.floor(x/9))+Math.abs(Math.floor(z/7)))%3!==0}
    return c=>{
      const ends=c.track.zones.flatMap(([d],i)=>[d-1,d+1]),cells=grid(c,ends,6)
      const step=Math.max(1,cells.length/36),list=[];for(let i=0;i<cells.length;i+=step)list.push(cells[Math.floor(i)])
      vergeLand.set(c,land)
      try{return list.map(a=>[a,...digest(w.trackSection(c,kit,a,a+60).group)])}
      finally{vergeLand.delete(c)}
    }
  }
}
for(const [name,load] of Object.entries(sets)){
  if(only.length&&!only.includes(name))continue
  const run=await load(),rows={},start=Date.now()
  let failed=0
  for(const {id,c} of courses){
    try{rows[id]=run(c)}catch(e){rows[id]=[['error',String(e)]];if(failed++<3)console.error(name,id,e.stack.split('\n').slice(0,4).join('\n'))}
  }
  fs.writeFileSync(path.join(out,'shapes-'+name+'.json'),JSON.stringify(rows))
  console.log(name,Object.values(rows).reduce((n,r)=>n+r.length,0)+'칸',failed+'개 노선 실패',((Date.now()-start)/1000).toFixed(1)+'초')
}
