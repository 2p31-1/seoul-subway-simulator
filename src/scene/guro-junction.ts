import * as T from 'three'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {mix,smoothstep} from '../lines.ts'
import {guroMappedYard,guroOffsets,guroPlayer,guroStation} from './guro-yard.ts'
import {railCentre} from './turnout.ts'
import {supports,suspension} from './catenary.ts'

// Metres SW along the Guro platforms and metres to the right, sampled
// from OSM in platform order. Lengths are measured along each road.
// 311725639/666: the two Gyeongbu flyovers over 315014331/311725625.
// 314992663: only the Incheon-bound local climbs a second time at Guil.
// 311725637, 311747037, 311747022, 311725619, 311725692, 311747036,
// 589960561, 772081521: bypasses, express roads, depot and main lines.
// Heights and pier positions are estimates. See railroad.tistory.com/11021484.
// Gyeongbu approach footage: https://www.youtube.com/watch?v=S9hQu2RW5nw&t=1970s
type Pair=[number,number]
const knots=[145,245,315,365,410,450,490,530,575,625,675,740,810,900,1000,1100]
const atlas:Pair[][]=[
  [[145,15],[245,19],[315,21],[365,22],[409,20],[449,13],[487,1],[524,-15],[561,-40],[598,-74],[629,-112],[666,-166],[705,-224],[754,-299],[815,-379],[883,-452]],
  [[145,11],[245,12],[315,13],[365,15],[410,17],[449,23],[489,30],[528,40],[571,52],[618,68],[665,85],[727,106],[793,128],[878,157],[973,190],[1068,220]],
  [[145,0],[245,4],[315,6],[364,7],[409,6],[449,0],[487,-12],[523,-29],[562,-52],[598,-86],[630,-125],[666,-179],[703,-239],[749,-316],[805,-399],[871,-473]],
  [[145,-4],[245,-3],[315,-2],[365,-1],[410,2],[449,8],[488,19],[526,30],[569,44],[617,60],[664,76],[725,98],[791,120],[877,149],[972,181],[1067,210]],
  [[145,-16],[245,-13],[315,-12],[365,-11],[410,-13],[449,-20],[488,-31],[524,-48],[562,-72],[599,-105],[631,-144],[670,-196],[712,-251],[765,-324],[828,-402],[898,-473]],
  [[145,-20],[245,-22],[315,-22],[365,-22],[410,-21],[450,-17],[489,-11],[528,0],[570,15],[616,34],[662,55],[721,82],[785,109],[870,140],[964,173],[1059,205]],
  [[145,-31],[245,-30],[314,-36],[364,-40],[409,-42],[449,-44],[489,-46],[528,-51],[572,-64],[618,-83],[659,-110],[708,-154]],
  [[145,-34],[245,-36],[315,-36],[365,-36],[410,-34],[450,-29],[488,-20],[527,-8],[568,8],[614,29],[660,49],[719,77],[783,103],[868,134],[962,167],[1057,199]],
  [[145,-46],[245,-49],[315,-54],[364,-59],[409,-63],[449,-69],[487,-78],[525,-92],[565,-114],[605,-143],[641,-178],[679,-230],[714,-291],[763,-366],[829,-441],[900,-511]],
  [[145,-51],[244,-57],[313,-70],[361,-83],[404,-98],[441,-112],[478,-129],[513,-148],[552,-170],[594,-196],[634,-227],[684,-269],[734,-318],[798,-381],[869,-451],[940,-522]],
  [[145,-55],[245,-62],[313,-75],[362,-88],[404,-102],[442,-116],[478,-133],[513,-152],[552,-174],[594,-201],[633,-232],[683,-274],[733,-323],[796,-388],[868,-457],[940,-527]],
  [[145,-46],[245,-40],[315,-44],[365,-45],[410,-47],[450,-48],[489,-51],[529,-56],[572,-69],[618,-88],[659,-116],[708,-159]]
]

// The south leg of the Guro triangle (311725616 / 187632629).
const triangle:Pair[]=[[927,154],[872,131],[844,118],[817,104],[788,85],[764,64],[746,44],[729,21],[711,-12],[702,-37],[693,-72],[689,-105],[692,-143],[698,-176],[713,-217],[733,-252],[783,-329],[816,-370],[837,-395],[898,-473]]

// The two upper roads run on as twin viaducts towards Gasan Digital Complex
// (OSM 311725666, 311747037), join (625513373, 311725641) and come down to the
// other tracks on 773670504. Cab window footage 1,016-1,177 m after Gasan
// (#54175-#54177) shows the plain concrete side. Heights are estimates.
const beyond:Record<number,Pair[]>={
  2:[[871,-473],[891,-493],[1129,-728],[1231,-827],[1272,-867],[1381,-971],[1438,-1029],[1470,-1068],[1499,-1111],[1539,-1180],[1605,-1297],[1690,-1453]],
  8:[[900,-511],[1124,-733],[1164,-770],[1231,-827]]
}
/** Players on the low roads, who pass beside the viaducts. */
const lowRoads=new Set([0,4,9,10])
const deckEnd=1950
const fall=[[0,27.3],[300,26.4],[400,26.2],[505,25.4],[800,22.8],[1000,21],[1100,20.55],[9999,20.55]]
const heightAt=(s:number)=>{
  let i=1
  while(fall[i][0]<s)i++
  const [a,p]=fall[i-1],[b,q]=fall[i]
  return mix(p,q,(s-a)/(b-a))
}
const nearPath=(row:Pair[],u:number,q:number,room:number)=>{
  for(let i=1;i<row.length;i++){
    const [a,l]=row[i-1],[b,r]=row[i],dx=b-a,dz=r-l
    const f=Math.max(0,Math.min(1,((u-a)*dx+(q-l)*dz)/(dx*dx+dz*dz)))
    if(Math.hypot(a+f*dx-u,l+f*dz-q)<room)return true
  }
  return false
}

export function guroRightOfWay(c:Course,x:number,z:number){
  if(guroStation(c)===undefined)return false
  if(guroMappedYard(c,x,z))return true
  const u=-.663*(x+8460.7)+.748*(z-6938.5),q=-.748*(x+8460.7)-.663*(z-6938.5)
  if(u>865&&u<1700&&q< -465&&lowRoads.has(guroPlayer(c))&&Object.values(beyond).some(row=>nearPath(row,u,q,3.1)))return true
  if(u<143||u>1090||q< -550||q>245)return false
  for(const p of [...atlas,triangle]){
    for(let i=1;i<p.length;i++){
      const [a,l]=p[i-1],[b,r]=p[i],dx=b-a,dz=r-l
      if(Math.abs(u-a)>Math.abs(dx)+5)continue
      const f=Math.max(0,Math.min(1,((u-a)*dx+(q-l)*dz)/(dx*dx+dz*dz)))
      if(Math.hypot(a+f*dx-u,l+f*dz-q)<5)return true
    }
  }
  return false
}

export function guroBounds(c:Course){
  const start=guroStation(c)
  if(start===undefined)return
  const u=start+145*c.dir,z=start+1100*c.dir
  return {start,a:Math.min(u,z),b:Math.max(u,z),player:guroPlayer(c)}
}
type Junction=NonNullable<ReturnType<typeof guroBounds>>
const guil=new Map([[3,0],[1,9.4],[5,-2.5],[7,-7.5]])
// From the low roads the neighbour is the other low road; the upper pair keeps
// its own place beside them.
const mates=[4,3,0,1,9,7,7,5,4,10,9]
function sample(row:Pair[],t:number):Pair{
  let i=1
  while(i<row.length-1&&knots[i]<t)i++
  const a=knots[i-1],z=knots[i],f=(t-a)/(z-a)
  const component=(k:number)=>{
    const slope=(j:number)=>{
      const l=Math.max(j-1,0),r=Math.min(row.length-1,j+1)
      return (row[r][k]-row[l][k])/(knots[r]-knots[l])
    }
    return mix(row[i-1][k],row[i][k],f*f*(3-2*f))+
      (z-a)*f*(1-f)*((1-f)*slope(i-1)-f*slope(i))
  }
  return [component(0),component(1)]
}

// Only the running road follows the simulation profile. Match its
// neighbours to the same vertical datum at the two section boundaries.
function grade(i:number,t:number){
  const climb=smoothstep(145,345,t)
  switch(i){
    case 0:return 21.9+4.4*climb-5.8*smoothstep(865,1148,t)
    case 2:return 21.9+4.4*climb+1.7*(smoothstep(550,780,t)-smoothstep(835,1462,t))
    case 3:return 21.9-4.4*climb+8.8*smoothstep(620,1000,t)
    case 4:return 21.9+4.4*climb-7.1*smoothstep(473,773,t)+1.3*smoothstep(818,1123,t)
    case 8:return 21.9-1.4*smoothstep(145,510,t)+5.8*smoothstep(510,808,t)
    case 9:case 10:return 21.9-4.4*smoothstep(145,400,t)+3*smoothstep(970,1450,t)
    default:return 21.9-4.4*climb
  }
}

type Axis={t:number,p:T.Vector3}
type Road={id:number,nodes:Axis[]}
type Plan={roads:Road[],beyond:Road[],clear:(p:T.Vector3,bottom:number,top:number,r:number,skip?:number)=>boolean}
const plans=new WeakMap<Course,Plan>()
function build(c:Course,j:Junction){
  const {player,start}=j,dir=c.dir
  const position=(id:number,t:number):T.Vector3=>{
    const p=c.frame(start+t*dir)
    if(id===player)return new T.Vector3(p.x,p.y,p.z)
    const [u,q]=sample(atlas[id],t),[a,r]=sample(atlas[player],t)
    const delta=new T.Vector3(-.663*(u-a)-.748*(q-r),grade(id,t)-p.y,.748*(u-a)-.663*(q-r))
    const normal=(x:number,h:number)=>new T.Vector3(-p.dz*x*dir,h-p.y,p.dx*x*dir)
    const entry=(guroOffsets[id]??guroOffsets[8])-guroOffsets[player]
    delta.lerp(normal(entry,p.y),1-smoothstep(145,218,t))
    const local=guil.get(id),reference=guil.get(player)
    if(local!==undefined&&reference!==undefined)
      delta.lerp(normal(local-reference,id===3?26.3:17.5),smoothstep(913,1100,t))
    else if(id===mates[player])
      delta.lerp(normal(dir*4.3,p.y),smoothstep(890,1100,t))
    const point=delta.add(new T.Vector3(p.x,p.y,p.z))
    // One set of rails until the depot lead splits from platform 9.
    if(id===11&&t<235)return point.lerp(position(8,t),1-smoothstep(175,235,t))
    return point
  }
  const roads:Road[]=atlas.map((_,id)=>{
    const nodes:Axis[]=[]
    const end=id===6||id===11?740:1100
    for(let t=id===11?175:145;t<=end;t+=5)nodes.push({t,p:position(id,t)})
    return {id,nodes}
  })
  // The triangle leaves the down express and climbs over the two depot
  // leads. Tie both ends to the rendered rails, not just the OSM datum.
  const first=position(7,960),last=position(0,1100)
  const world=([u,q]:Pair)=>new T.Vector3(-8460.7-.663*u-.748*q,0,6938.5+.748*u-.663*q)
  const begin=first.clone().sub(world(triangle[0])),end=last.clone().sub(world(triangle.at(-1)!))
  const controls=triangle.map((pair,i)=>{
    const f=i/(triangle.length-1),p=world(pair).add(begin.clone().lerp(end,f))
    p.y=mix(first.y,26.3,smoothstep(0,.6,f))+(last.y-26.3)*smoothstep(.77,1,f)
    return {t:960-300*Math.sin(Math.PI*f)+140*f,p}
  })
  const nodes:Axis[]=[controls[0]]
  for(let i=1;i<controls.length;i++){
    const u=controls[i-1],z=controls[i],n=Math.ceil(u.p.distanceTo(z.p)/5)
    for(let k=1;k<=n;k++)
      nodes.push({t:mix(u.t,z.t,k/n),p:u.p.clone().lerp(z.p,k/n)})
  }
  roads.push({id:atlas.length,nodes})
  // A small metric grid keeps piers and catenary posts out of the lower
  // routes, including the diagonal crossings between survey samples.
  const cells=new Map<number,{id:number,p:T.Vector3}[]>()
  const key=(p:T.Vector3)=>Math.floor(p.x/8)*65536+Math.floor(p.z/8)
  for(const {id,nodes} of roads)for(let i=1;i<nodes.length;i++){
    const a=nodes[i-1].p,z=nodes[i].p,n=Math.ceil(a.distanceTo(z)/1.4)
    for(let k=0;k<=n;k++){
      const p=a.clone().lerp(z,k/n),cell=key(p)
      let points=cells.get(cell)
      if(!points){points=[];cells.set(cell,points)}
      points.push({id,p})
    }
  }
  const clear=(p:T.Vector3,bottom:number,top:number,r:number,skip=-1)=>{
    const cell=key(p)
    for(const i of [-65536,0,65536])for(let k=-1;k<=1;k++){
      const points=cells.get(cell+i+k)
      if(points)for(const {id,p:q} of points){
        if(id===skip||bottom>q.y+6.64||top<q.y-.41)continue
        if((p.x-q.x)**2+(p.z-q.z)**2<(r+1.99)**2)return false
      }
    }
    return true
  }
  // Beyond the fork the mapped points take over within sixty metres.
  const more=lowRoads.has(player)?[2,8].map(id=>{
    const from=roads[id].nodes.at(-1)!,nodes:Axis[]=[from],points=beyond[id].map(world)
    const off=from.p.clone().sub(points[0]);off.y=0
    let s=0
    for(let i=1;i<points.length&&s<1100;i++){
      const u=points[i-1],v=points[i],n=Math.ceil(u.distanceTo(v)/5),step=u.distanceTo(v)/n
      for(let k=1;k<=n&&s<1100;k++){
        s+=step
        const p=u.clone().lerp(v,k/n).addScaledVector(off,1-smoothstep(0,60,s))
        p.y=mix(from.p.y,heightAt(s),smoothstep(0,120,s))
        nodes.push({t:1100+s,p})
      }
    }
    return {id:100+id,nodes}
  }):[]
  return {roads,beyond:more,clear}
}

function layout(c:Course,j:Junction){
  let plan=plans.get(c)
  if(!plan){plan=build(c,j);plans.set(c,plan)}
  return plan
}
export {layout as guroJunctionLayout}
export function guroUpperRoad(id:number,t:number){
  if(id>=100)return t<deckEnd
  return (id===0||id===2||id===4)&&t>262||id===3&&t>620||id===8&&t>515||id===atlas.length
}

// Interpolate on the same five-metre chords used to draw the rails.
export function guroTraffic(c:Course,d:number,inner:boolean){
  if(c.line.code!=='K1')return
  const j=guroBounds(c)
  if(!j||d<j.a||d>j.b)return
  const id=c.dir>0?(inner?5:1):(inner?7:3)
  const {nodes}=layout(c,j).roads[id]
  const index=((d-j.start)*c.dir-145)/5
  const i=Math.min(nodes.length-2,Math.max(0,Math.floor(index)))
  return nodes[i].p.clone().lerp(nodes[i+1].p,index-i)
}

const girder=new T.BoxGeometry(),up=new T.Vector3(0,1,0)
const steel=0x648584,edge=0x9db3aa
function beams(b:Batch){
  return (u:T.Vector3,v:T.Vector3,key:string,width:number,h:number,color:number,roll=0)=>{
    const axis=v.clone().sub(u),length=axis.length()
    axis.normalize()
    const side=new T.Vector3().crossVectors(up,axis).normalize()
    const m=new T.Matrix4().makeBasis(side,new T.Vector3().crossVectors(axis,side),axis)
    if(roll)m.multiply(new T.Matrix4().makeRotationZ(roll))
    m.scale(new T.Vector3(width,h,length+.048)).setPosition(u.clone().lerp(v,.5))
    b.add(girder,key,m,color)
  }
}
export function guroJunction(b:Batch,a:number,z:number,j:Junction){
  const c=b.course
  const {roads,clear}=layout(c,j)
  const gauge=railCentre(c.line.train.gauge)
  const beam=beams(b)
  // These supports follow the actual wire grid, even in the reverse
  // direction. Where an overpass is close, use a suspended arm.
  supports(a,z,d=>{
    const t=(d-j.start)*c.dir
    const under=guil.has(j.player)&&t>358&&t<560
    const p=b.coord(d,0,0)
    const side=[-1,1].find(s=>clear(b.coord(d,s*2.43,0),p.y-.56,p.y+6.5,.21))
    if(under&&!side){
      suspension(b,d,0,1,6.7)
      return
    }
    if(!side)return
    const post=side*2.43
    b.box('cement',d,post,-.08,.49,.99,.52,0x999890)
    b.box('steel',d,post,3.34,.21,6.4,.23,0x929593)
    b.box('steel',d,post*.36,6.44,3.27,.14,.17,0x929593)
    b.rod('steel',b.coord(d,post,5.41),b.coord(d,post*.6,6.44),.035,0x858580)
    suspension(b,d,0,side,6.4)
  })
  drawRoads(b,a,z,j,roads,clear,beam,gauge)
}
/** The upper roads after the fork, beside the player's low road. */
export function guroViaducts(b:Batch,a:number,z:number,j:Junction){
  if((z-j.start)*b.course.dir<1100&&(a-j.start)*b.course.dir<1100)return
  const {beyond,clear}=layout(b.course,j)
  if(beyond.length)drawRoads(b,a,z,j,beyond,clear,beams(b),railCentre(b.course.line.train.gauge))
}
function drawRoads(b:Batch,a:number,z:number,j:Junction,roads:Road[],clear:Plan['clear'],beam:ReturnType<typeof beams>,gauge:number){
  const c=b.course
  for(const {id,nodes} of roads){
    const player=id===j.player
    for(let i=1;i<nodes.length;i++){
      const first=nodes[i-1],last=nodes[i],t=(first.t+last.t)*.5
      const d=j.start+c.dir*t
      if(d<a||d>=z)continue
      const u=first.p,v=last.p,delta=v.clone().sub(u),length=delta.length()
      const normal=new T.Vector3(-delta.z,0,delta.x).normalize()
      const at=(f:number,x:number,h:number)=>u.clone().lerp(v,f).addScaledVector(normal,x).addScaledVector(up,h)
      const slab=(key:string,x:number,y:number,w:number,h:number,col:number)=>beam(at(0,x,y),at(1,x,y),key,w,h,col)
      const high=guroUpperRoad(id,t)
      // Towards Gasan the spans are grey concrete boxes on round piers (#54176,
      // #54177, #54178). Green girders cross the stream only (#54179).
      const concrete=t>860,key=concrete?'cement':'paint',girder=concrete?0xa3a099:steel,flange=concrete?0x96938c:edge
      if(!player){
        slab('stone',0,-.345,3.49,.18,0x9d8e7b)
        for(const s of [-1,1]){
          slab('steel',s*gauge,-.085,.092,.142,0x744f3b)
          slab('chrome',s*gauge,-.012,.067,.027,0xc6c6bb)
        }
        const n=Math.ceil(length/.74)
        for(let k=0;k<n;k++){
          const f=(k+.5)/n
          beam(at(f,-1.19,-.211),at(f,1.19,-.211),'sleeper',.225,.12,0x8e8479)
        }
        for(const h of [4.6,5.69])slab('steel',0,h,.033,.034,0x4f4941)
        b.rod('steel',at(.5,0,4.6),at(.5,0,5.69),.013,0x64615a)
        if(i%6===1){
          const s=[1,-1].find(k=>clear(at(0,2.34*k,0),u.y-.4,u.y+6.28,.2))
          if(s){
            const post=at(0,s*2.34,0)
            b.block('steel',post.x,post.y+2.97,post.z,.18,6.74,.18,0x89918e)
            beam(at(0,s*2.34,6.19),at(0,-s*.41,6.19),'steel',.115,.156,0x89918e)
            b.rod('steel',at(0,0,6.19),at(0,0,5.69),.049,0x5c4940)
          }
        }
      }
      if(!high){
        slab('stone',0,-3.48,3.94,6.1,0x898172)
        // Shared fill at the throat falls away towards the diving roads.
        // Keep both the shoulder and its toe clear of adjacent rails.
        for(const s of [-1,1]){
          const x=s*3.93
          if(![0,.5,1].every(f=>clear(at(f,x,0),u.y-4.98,u.y-.2,2.6,id)))continue
          if(t>615&&guil.has(id)){
            // Flat fill between the low roads on the approach to the
            // Guil bridge. The vertical end of the fill is its abutment.
            slab('stone',s*3.92,-3.65,4.06,6.01,0x948977)
            continue
          }
          beam(at(0,x,-2.71),at(1,x,-2.71),'stone',6.35,.25,0x928970,s*.79)
        }
        continue
      }
      slab('cement',0,-.655,4.18,.487,0xb0aba1)
      for(const s of [-1,1]){
        slab(key,s*1.52,-1.11,.43,1.09,girder)
        slab(key,s*1.52,-1.65,.71,.095,flange)
        const x=s*2.02
        if(!clear(at(.5,x,0),u.y-.2,u.y+1.08,.14,id))continue
        slab('cement',x,-.29,.21,.54,0x9b9b91)
        for(const h of [.42,.95])slab('steel',x,h,.072,.065,edge)
        for(const f of [0,.5]){
          const p=at(f,x,.43)
          b.block('steel',p.x,p.y,p.z,.075,1.11,.075,edge)
        }
      }
      if(i%6===0&&clear(u,10,u.y-1.7,1.48)){
        const h=u.y-11.75
        if(concrete)for(let k=0;k<12;k++){
          const [p,q]=[k,k+1].map(k=>k/12*2*Math.PI),r=.92
          const side=(q:number,y:number)=>new T.Vector3(u.x+r*Math.cos(q),y,u.z+r*Math.sin(q))
          b.quad('column',side(p,10),side(p,10+h),side(q,10+h),side(q,10),0xb5b0a3)
        }else b.block('column',u.x,10+h/2,u.z,1.95,h,1.95,0x9a9891)
        const cap=at(0,0,-2.11)
        b.block('cement',cap.x,cap.y,cap.z,4.17,.87,1.81,0xa5a29b,Math.atan2(delta.x,delta.z))
      }
    }
  }
}
