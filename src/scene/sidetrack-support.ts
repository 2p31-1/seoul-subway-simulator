import {BoxGeometry,Matrix4} from 'three'
import {mix,smoothstep} from '../lines.ts'
import type {Clearance} from './clearance.ts'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {gapAt,sidingAt} from './way.ts'
import {fourAprons} from './wide-yards.ts'
import {yongsanTracks} from './yongsan-tracks.ts'

type Terrain={ground(x:number,z:number):number}
type Yards=Record<string,number[][]>
type Node={x:number,z:number,y:number,edges:{to:Node,drop:number}[]}
const key=(x:number,z:number)=>x+','+z

// Check mapped neighbours as well as the player's clearance. The owner
// of an 18 m section is at most 9.1 m from either end, even across tiles.
export function sidetrackMastClear(yards:Yards,x:number,z:number,room=1.8){
  for(let i=Math.floor((x-11)/250);i<=Math.floor((x+11)/250);i++)
    for(let j=Math.floor((z-11)/250);j<=Math.floor((z+11)/250);j++){
      for(const [a,b,u,v] of yards[key(i,j)]??[]){
        if(Math.abs(x-(a+u)/2)>11||Math.abs(z-(b+v)/2)>11)continue
        const dx=u-a,dz=v-b
        const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
        if((x-a-dx*t)**2+(z-b-dz*t)**2<room**2)return false
      }
    }
  return true
}

// The mapped sidings run past the platforms, whose floors reach beyond the
// swept space of the player's roads. No mast stands on them.
export function onPlatform(c:Course,x:number,z:number,room=.4){
  for(const st of c.stations){
    const reach=st.half+room
    if(st.absent||(x-st.stop.x)**2+(z-st.stop.y)**2>(reach+60)**2)continue
    let d=st.d,f=c.frame(d)
    for(let i=0;i<3;i++){
      d+=(x-f.x)*f.dx+(z-f.z)*f.dz
      f=c.frame(d)
    }
    if(Math.abs(d-st.d)>reach)continue
    const v=(z-f.z)*f.dx-(x-f.x)*f.dz
    const four=fourAprons(c,st)
    if(four){
      if(v>four[0].left-room&&v<four[1].right+room)return true
      continue
    }
    const roads=[0,gapAt(c,d),sidingAt(c,d),gapAt(c,d)-sidingAt(c,d)]
    const out=st.layout==='side'?st.edge+(st.width??0)+room:0
    if(v>Math.min(...roads)-out&&v<Math.max(...roads)+out)return true
  }
  return false
}

// On the Yongsan Line, a fan of ground-level roads runs under the
// player's flyover and the KTX approach. Use the lower Line 1 alignment
// for parallel roads. Matching by proximity alone hides the crossings.
function yongsanLevel(land:Terrain,c:Course,nodes:Map<string,Node>){
  const road=yongsanTracks(c)?.oneDown
  if(!road)return
  const origin=road.point(-580)
  for(const p of nodes.values()){
    if(Math.hypot(origin.x-p.x,origin.z-p.z)>185)continue
    let q=origin
    for(let i=0;i<2;i++)q=road.point(q.s+(p.x-q.x)*q.dx+(p.z-q.z)*q.dz)
    const distance=Math.hypot(p.x-q.x,p.z-q.z)
    const blend=Math.max(smoothstep(51,76,distance),smoothstep(80,165,Math.abs(q.s-origin.s)))
    if(blend===1||!p.edges.some(({to})=>{
      const dx=to.x-p.x,dz=to.z-p.z
      return Math.abs(dx*q.dx+dz*q.dz)>.97*Math.hypot(dx,dz)
    }))continue
    p.y=Math.max(land.ground(p.x,p.z),mix(q.y-.58,p.y,blend))
  }
}

// yards.py splits mapped surface railways into sections at most 18 m long.
// Solve one connected component at a time, including its neighbours across
// tile boundaries. A junction must have the same level whichever tile loads
// first. Only the scenery is adjusted, never the playable track profile.
export class SidetrackLevels{
  private levels=new Map<string,number>()
  private tiles=new Map<string,Map<string,number[][]>>()

  private rows(yards:Yards,i:number,j:number,id:string){
    const tile=key(i,j)
    if(!yards[tile])return
    let rows=this.tiles.get(tile)
    if(!rows){
      rows=new Map()
      for(const row of yards[tile])for(const k of [0,2]){
        const node=key(row[k],row[k+1])
        if(!rows.has(node))rows.set(node,[])
        rows.get(node)!.push(row)
      }
      this.tiles.set(tile,rows)
    }
    return rows.get(id)
  }
  at(land:Terrain,yards:Yards,envelope:Clearance,c:Course,x:number,z:number){
    const id=key(x,z),cached=this.levels.get(id)
    if(cached!==undefined)return cached
    const nodes=new Map<string,Node>()
    // Line 4 shares the Ansan line's embankments south of Geumjeong.
    const follow=/^K[1c-fhi]/.test(c.line.code)||c.line.code==='K4'&&z>21000
    const point=(x:number,z:number):Node=>{
      const k=key(x,z),prior=nodes.get(k)
      if(prior)return prior
      const ground=land.ground(x,z)
      let y=ground
      if(follow){
        const {height,distance}=envelope.adjacent(x,z)
        // A deep road cutting below the railway must not make one endpoint
        // fall to the street. Conversely, never pull a surface yard underground.
        // The Gyeongbu line stays up where Line 4 goes under it.
        const rail=c.line.code==='K4'&&z<21200?Math.max(height,45.5):height
        y=mix(Math.max(ground,rail-.58),ground,smoothstep(23,58,distance))
      }
      const p={x,z,y,edges:[]}
      nodes.set(k,p)
      return p
    }
    const first=point(x,z)
    for(const [k,p] of nodes){
      // Ownership is by the segment midpoint, at most 9.1 m away.
      for(let i=Math.floor((p.x-10)/250);i<=Math.floor((p.x+10)/250);i++)
        for(let j=Math.floor((p.z-10)/250);j<=Math.floor((p.z+10)/250);j++){
          for(const [x,z,u,v] of this.rows(yards,i,j,k)??[]){
            const q=p.x===x&&p.z===z?point(u,v):point(x,z)
            p.edges.push({to:q,drop:.08*Math.hypot(p.x-q.x,p.z-q.z)})
          }
        }
    }
    if(c.line.code==='Kc')yongsanLevel(land,c,nodes)
    // Carry high points out along the rails, raising only the lower end
    // of a steep segment. 8% is a scenery limit, not a surveyed gradient.
    const queue=[...nodes.values()]
    for(let n=0;n<queue.length;n++){
      const p=queue[n]
      for(const {to,drop} of p.edges)if(to.y<p.y-drop){
        to.y=p.y-drop
        queue.push(to)
      }
    }
    for(const [k,p] of nodes)this.levels.set(k,p.y)
    return first.y
  }
}

const width=4.88,stoneWidth=3.85
const wall=new BoxGeometry()
const vertices=wall.attributes.position
for(let i=0;i<vertices.count;i++)if(vertices.getY(i)>0)
  vertices.setX(i,vertices.getX(i)*4.13/width)
wall.computeVertexNormals()

// The cut ground is piecewise linear on 32 m triangles. The largest drop
// below a straight bed occurs at a corner, a mesh edge crossing or an
// enclosed grid vertex. Keep the footing centred vertically under the ramp.
export function sidetrackBed(land:Terrain,[x,z,u,v]:number[],y:number,h:number){
  const dx=u-x,dz=v-z,dy=h-y,length=Math.hypot(dx,dz)
  const nx=dz/length,nz=-dx/length
  const extend=Math.min(.1,.13/Math.hypot(length,dy))
  let drop=0
  const check=(a:number,b:number)=>{
    const t=((a-x)*dx+(b-z)*dz)/(length*length)
    drop=Math.max(drop,y+dy*t-land.ground(a,b))
  }
  const corner=(t:number,r:number)=>[x+t*dx+nx*r,z+t*dz+nz*r]
  const corners=[corner(-extend,-width/2),corner(-extend,width/2),
    corner(1+extend,width/2),corner(1+extend,-width/2)]
  for(let i=0;i<4;i++){
    const [a,b]=corners[i],[c,d]=corners[(i+1)%4]
    check(a,b)
    for(const [s,t] of [[a,c],[b,d],[a+b,c+d]]){
      const grid=Math.ceil(Math.min(s,t)/32)*32
      if(grid>Math.min(s,t)&&grid<Math.max(s,t)){
        const f=(grid-s)/(t-s)
        check(mix(a,c,f),mix(b,d,f))
      }
    }
  }
  const a=Math.round((x+u)/64)*32,b=Math.round((z+v)/64)*32
  if(Math.abs((a-x)*nx+(b-z)*nz)<=width/2&&
    Math.abs((a-(x+u)/2)*dx+(b-(z+v)/2)*dz)<=length*length*(.5+extend))check(a,b)
  const scale=1+2*extend
  return new Matrix4().set(
    width*nx,0,dx*scale,(x+u)/2,
    0,.61+drop,dy*scale,(y+h)/2+.035-drop/2,
    width*nz,0,dz*scale,(z+v)/2,
    0,0,0,1)
}

// One gravel bed on level ground. For deep cuts let a tapered retaining
// wall take the load under the ballast, including the outside of bends.
export function drawSidetrackBed(b:Batch,paving:BoxGeometry,land:Terrain,row:number[],y:number,h:number){
  const bed=sidetrackBed(land,row,y,h)
  const top=bed.clone(),e=top.elements
  e[0]*=stoneWidth/width
  e[2]*=stoneWidth/width
  if(e[5]>1.25){
    e[5]=.61
    e[13]=(y+h)/2+.035
    bed.elements[5]-=.55
    bed.elements[13]-=.275
    b.add(wall,'seoul-pier',bed,0x99968c)
  }
  b.add(paving,'stone',top,0x80776d)
}
