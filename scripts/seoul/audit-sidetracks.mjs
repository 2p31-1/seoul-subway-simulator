// node scripts/seoul/audit-sidetracks.mjs [K1 Kf ...]
// Surface scenery from seoul-yards.bin only. It excludes mapped bridges
// and tunnels. Dedicated track models have their own structure tests.
import {underpassRoof} from '../../src/scene/daebang.ts'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {departure,routes} from '../../src/seoul/network.ts'
import {decodeCover} from '../../src/seoul/cover.ts'
import {Clearance} from '../../src/scene/clearance.ts'
import {roadGrade} from '../../src/scene/road-grade.ts'
import {riverCover,setHanWater} from '../../src/scene/riverside.ts'
import {SeoulLand,bridgeRoads} from '../../src/scene/seoul-land.ts'

const bytes=name=>gunzipSync(readFileSync(new URL('../../native/assets/data/seoul-'+name+'.bin',import.meta.url)))
let loaded
// Without `graded` the ground is the bare elevation grid with the railway cut.
export function scenery(key,dir,booking,graded=true){
  const start=booking?booking.run[4][0][0]:dir>0||key==='K2'?0:key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
  const {plan,tracks}=departure(db,key,start,dir,booking)
  const c=new Course(plan.line,dir,tracks),clearance=new Clearance(c)
  if(!loaded)setHanWater(Uint8Array.from(bytes('han-water')).buffer)
  const {source,raster,cover,yards}=loaded??={
    source:JSON.parse(bytes('streets'))[0],raster:JSON.parse(bytes('dem')),
    cover:decodeCover(Uint8Array.from(bytes('cover')).buffer),yards:JSON.parse(bytes('yards'))
  }
  const land=new SeoulLand({},c,{},clearance),roads=bridgeRoads(c,source)
  Object.assign(land,{roads,raster,cover:riverCover(c,cover),yards})
  land.shapeTerrain()
  if(graded)land.roadSurface=roadGrade(c,land,clearance,roads)
  return land
}

// Same 5x5 street tiles and portal visibility as Skyline.update and
// SeoulLand.stream, sampled along the route, independent of camera yaw.
function* visible(land){
  const c=land.c,seen=new Set()
  for(let d=0;d<c.length+4;d+=4){
    if(c.tunnel(d)&&c.tunnel(d+335)&&c.tunnel(d-335))continue
    const {x,z}=c.frame(d),i=Math.floor(x/250),j=Math.floor(z/250)
    const id=i+','+j
    if(seen.has(id))continue
    seen.add(id)
    for(let a=i-2;a<=i+2;a++)for(let b=j-2;b<=j+2;b++){
      const tile=a+','+b
      if(!land.yards[tile]||seen.has('tile'+tile))continue
      seen.add('tile'+tile)
      yield* land.yards[tile]
    }
  }
}

// Read the emitted transforms, including the bed's pitch and overlap.
// Sample the actual underside independently of the renderer's depth solver.
export function audit(land,rows=visible(land)){
  const {line,dir}=land.c
  const out={key:line.code,dir,rows:0,beds:0,points:0,raisedEdges:0,floating:0,masts:0,mastGaps:0,
    steepCuts:0,railGaps:0,joins:0,maxGap:0,examples:[]}
  const joins=new Map()
  const probe=Object.create(land)
  let levels,bed,wall,rails,foot,seat
  probe.formation=(x,z)=>{
    const y=land.formation(x,z)
    levels.push(y)
    return y
  }
  const b={add(_geometry,key,matrix,color){
    if(key==='stone')bed=matrix.elements
    if(key==='seoul-pier')wall=matrix.elements
    if(key==='cement'&&color===0x938f84)foot=matrix.elements
    if(key==='cement'&&color===0x8c8980)seat=matrix.elements
    if(key==='steel'&&color===0xb5aa98)rails.push(matrix.elements)
  }}
  for(const row of rows){
    out.rows++
    levels=[];bed=wall=foot=seat=null;rails=[]
    probe.sidetrack(b,row)
    const [x,z,u,v]=row,length=Math.hypot(x-u,z-v)
    const issue=(kind,gap)=>{
      out[kind]++
      if(out.examples.length<5)out.examples.push({kind,row,gap:+gap.toFixed(3)})
    }
    if(!bed){
      // Dedicated yards, water and clearance exclusions are intentional.
      if(levels.length===2&&Math.abs(levels[0]-levels[1])>.18*length&&
        !land.onJunction((x+u)/2,(levels[0]+levels[1])/2+.593,(z+v)/2))
        issue('steepCuts',Math.abs(levels[0]-levels[1]))
      continue
    }
    if(rails.length!==2)throw Error('Expected a pair of rails at '+row)
    out.beds++
    if(foot){
      out.masts++
      // Project both foundations onto the ballast's transverse axis.
      const width=Math.hypot(bed[0],bed[2])
      const offset=e=>((e[12]-bed[12])*bed[0]+(e[14]-bed[14])*bed[2])/width
      const half=e=>Math.hypot(e[0],e[2])/2
      const gap=seat?Math.max(Math.abs(offset(seat))-half(seat)-width/2,
        Math.abs(offset(foot)-offset(seat))-half(foot)-half(seat),
        foot[13]-foot[5]/2-seat[13]-seat[5]/2):Math.abs(offset(foot))-half(foot)-width/2
      if(gap>.01)issue('mastGaps',gap)
    }
    if(wall){
      const gap=bed[13]-.5*bed[5]-(wall[13]+.5*wall[5])
      if(gap>.01)throw Error('Unsupported ballast at '+row)
      bed=wall
    }
    // Beds over the Daebang underpass stand on its roof slab.
    // A piece beside an island is drawn off its mapped line.
    const roof=land.c.track.han&&levels[0]>25?underpassRoof(bed[12],bed[14]):undefined
    const n=Math.ceil(length)
    let high=-Infinity,low=Infinity
    for(let i=0;i<=n;i++)for(const side of [-.5,0,.5]){
      const coord=k=>bed[12+k]+side*bed[k]-.5*bed[4+k]+(i/n-.5)*bed[8+k]
      const gap=coord(1)-(roof??land.ground(coord(0),coord(2)))
      if(!Number.isFinite(gap))throw Error('Invalid bed transform at '+row)
      high=Math.max(high,gap);low=Math.min(low,gap)
      out.points++
    }
    out.maxGap=Math.max(out.maxGap,high)
    if(low>.01)issue('floating',low)
    else if(high>.01)issue('raisedEdges',high)
    // Compare the pair centre at each mapped node, before end overlap.
    for(const [id,sign] of [[x+','+z,-1],[u+','+v,1]]){
      const level=rails.reduce((sum,e)=>sum+e[13]+sign*.5*e[9]*(1-.04/Math.hypot(e[8],e[9],e[10])),0)/2
      if(joins.has(id)){
        const gap=Math.abs(level-joins.get(id))
        out.joins++
        if(gap>.01)issue('railGaps',gap)
      }else joins.set(id,level)
    }
  }
  out.maxGap=+out.maxGap.toFixed(3)
  return out
}

if(import.meta.main){
  const selected=process.argv.slice(2)
  for(const key of selected.length?selected:Object.keys(routes))for(const dir of [1,-1]){
    const result=audit(scenery(key,dir))
    console.log(JSON.stringify({...result,key}))
    if(result.examples.length)process.exitCode=1
  }
}
