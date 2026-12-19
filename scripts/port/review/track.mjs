// 선로 이식 검수용 대조 자료. 모든 노선과 방향의 노선 자료와 웹 모듈의 결과를 폴더에 기록한다.
// PORT_MATH_WASM=… node scripts/port/review/track.mjs <폴더>
import './math.mjs'
import fs from 'node:fs'
import path from 'node:path'
const out=process.argv[2]
fs.mkdirSync(out,{recursive:true})
const {Course}=await import('../../../src/course.ts')
const {departure,routes}=await import('../../../src/seoul/network.ts')
const db=JSON.parse(fs.readFileSync(new URL('../../../public/data/seoul.json',import.meta.url)))
// JSON은 -0, NaN, 무한대를 잃으므로 글자로 남긴다.
const keep=(_,v)=>typeof v==='number'&&(!Number.isFinite(v)||Object.is(v,-0))?'#'+(Object.is(v,-0)?'-0':v):v
const save=(name,value)=>fs.writeFileSync(path.join(out,name+'.json'),JSON.stringify(value,keep))

// 순환선은 출발역마다 회전이 달라 여러 역에서 시작한다.
export const courses=[]
for(const key of Object.keys(routes)){
  const n=db[key==='K9X'?'K9':key]?.stops.length
  if(!n)continue
  for(const dir of [1,-1])for(const start of key==='K2'?[0,9,21,33]:[dir===1?0:n-1]){
    const {plan,tracks}=departure(db,key,start,dir)
    courses.push({id:key+(dir>0?'+':'-')+(key==='K2'?start:''),c:new Course(plan.line,dir,tracks)})
  }
}
save('courses',courses.map(({id,c})=>({id,dir:c.dir,line:c.line,track:{...c.track,service:undefined}})))

// 성수의 네 선로는 2호선과 성수 지선의 다른 방향까지 함께 읽는다.
save('seongsu',['K2','K2S'].flatMap(key=>{
  const {plan,tracks}=departure(db,key,0,1)
  return [1,-1].map(dir=>({dir,line:plan.line,track:{...tracks[key][dir>0?0:1],service:undefined}}))
}))

const probes=c=>{
  const list=[-520,-180,0,c.length,c.length+180,c.length+520]
  for(let i=0;i<240;i++)list.push(c.length*(i+.37)/240)
  for(const [d] of c.track.zones)list.push(d-.5,d,d+.5)
  for(const s of c.stations)list.push(s.d,s.d-s.half,s.d+s.half+.01)
  return list
}
const modules={
  async course(){
    return c=>({stations:c.stations.map(s=>[s.half,s.edge,s.outside?1:0]),
      at:probes(c).map(d=>{
        const f=c.frame(d),k=c.coach(d)
        return [d,f.x,f.y,f.z,f.dx,f.dz,f.yaw,f.pitch,f.roll,k.x,k.y,k.z,k.yaw,k.pitch,k.roll,
          c.limit(d),c.suggested(d),c.curvature(d),c.grade(d),c.tunnel(d)?1:0,c.layoutSign(d),
          ...d>=0&&d<=c.length?[c.surfaceLevel(d),c.chainage(d)]:[0,0]]
      })})
  },
  async bridges(){
    const m=await import('../../../src/scene/bridges.ts')
    return c=>({spans:m.spans(c).map(s=>[s.a,s.b,s.mid,s.truss?1:0]),at:probes(c).map(d=>[d,m.coveredCheongdam(c,d)?1:0,m.onTruss(c,d)?1:0])})
  },
  async han(){
    const m=await import('../../../src/scene/han.ts')
    const at=c=>c.track.han?Array.from({length:900},(_,i)=>Math.min(c.track.han.yongsan,c.track.han.noryangjin)-700+i*4.1):[c.length/2]
    return c=>at(c).map(d=>{const h=m.hanLayout(c,d);return [d,m.onHan(c,d)?1:0,...h?[h.pair,h.gap,h.y,...h.positions]:[],...m.hanSiding(c,d)]})
  },
  async yongsan(){
    const m=await import('../../../src/scene/yongsan-tracks.ts')
    return c=>{
      const hub=m.yongsanTracks(c)
      return hub?[[hub.yongsan,hub.from,hub.to],...['ktx','spur','down','up','oneDown','oneUp'].flatMap(k=>
        Array.from({length:160},(_,i)=>{const p=hub[k].point(-1950+i*12.3);return [p.s,p.x,p.y,p.z,p.dx,p.dz,p.yaw,p.pitch]}))]:[]
    }
  },
  async tunnel(){
    const m=await import('../../../src/scene/seoul-tunnel.ts'),t=await import('../../../src/scene/mountain-tunnel.ts')
    return c=>({bores:m.earlyBores(c).map(p=>[p.a,p.z,p.from,p.to,p.partition?1:0]),cuts:m.saetgangCuts(c),
      at:probes(c).filter(d=>d>=0&&d<c.length).map(d=>[d,m.lineNineShield(c,d)?1:0,m.lineNineArch(c,d)?1:0,m.boreSpacing(c,d,4.1),t.mountainSection(c,d)?1:0])})
  },
  async turnout(){
    const m=await import('../../../src/scene/turnout.ts'),s=await import('../../../src/scene/buffer-stop.ts')
    return c=>({stations:c.stations.map(st=>[-1,1].flatMap(k=>[m.platformReach(c,st,k),m.platformEnd(c,st,k),m.turnoutEnd(c,st,k)]).concat(m.platformAccess(c,st))),
      stop:[s.bufferStop(c)??-1e9,s.bufferSite(c)?.face??-1e9,s.bufferSite(c)?.dir??0]})
  },
  async noise(){
    const m=await import('../../../src/scene/verge.ts')
    return c=>m.routeBarriers(c).map(r=>[r.first,r.last,r.side,r.style])
  },
  async decks(){
    const m=await import('../../../src/scene/rail-ground.ts')
    return c=>m.railDecks(c).map(p=>[p.a,p.z,p.span??-1])
  },
  async way(){
    const m=await import('../../../src/scene/way.ts')
    return c=>probes(c).filter(d=>d>=0&&d<c.length).map(d=>[d,m.gapAt(c,d),m.sidingAt(c,d),m.outerAxis(c,d,-1),m.outerAxis(c,d,1),m.isTube(c,d)?1:0])
  },
  async catenary(){
    const m=await import('../../../src/scene/catenary.ts'),t=await import('../../../src/scene/catenary-types.ts'),r=await import('../../../src/scene/rigid-ocs.ts')
    return c=>probes(c).filter(d=>d>=0&&d<c.length).map(d=>{
      const p=m.overhead(c,d,0),q=m.overhead(c,d,4.1)
      return [d,t.supportType(c,d),r.rigidSection(c,d)?1:0,...[p,q].flatMap(v=>[v.x,v.y,v.top,v.feed,v.height,v.returnX,v.returnY,v.paired?1:0])]
    })
  },
  async wayside(){
    const m=await import('../../../src/scene/waysidePlan.ts')
    return c=>m.waysidePlan(c).map(s=>{
      const tail={grade:['gradient','length'],curve:['radius','left','cant','exit'],metres:['hundreds'],speed:['limit'],power:['action','to'],transition:['to']}[s.kind]
      if(s.kind==='signal'){const h=s.signal;return ['signal',h.d,h.role,h.control,h.station,h.reverse,h.id,h.end,h.following,...h.single??[]]}
      if('reverse' in s)return [s.kind,s.d,s.reverse]
      return [s.kind,s.d,s.post,...tail.map(k=>s[k]??(k==='exit'?false:'none'))]
    })
  }
}
const only=process.argv.slice(3)
for(const [name,load] of Object.entries(modules)){
  if(only.length&&!only.includes(name))continue
  const run=await load(),rows={}
  for(const {id,c} of courses){
    try{rows[id]=run(c)}catch(e){rows[id]=['error',String(e)];console.error(name,id,e.message)}
  }
  save(name,rows)
  console.log(name,Object.keys(rows).length)
}
