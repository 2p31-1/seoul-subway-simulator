import * as T from 'three'
import {Batch,random} from './geometry.ts'
import type {Course} from '../course.ts'
import type {Clearance} from './clearance.ts'
import type {SeoulLand} from './seoul-land.ts'
import {tree} from './seoul-facades.ts'
import {fixtures} from './road-crossing.ts'
import {lanes,type TrafficLane} from './road-traffic.ts'
import {cheongdamRoad} from './cheongdam.ts'
import {surveyRoads} from './road-survey.ts'
import {nearbyBusStops,type BusStop} from './bus-routes.ts'
import {busBerth,shelter,type Berth} from './bus-shelter.ts'

import {asphalt,sidewalk,marking,painted,streetMaterials,StreetSigns,streetLamp,indexStreets,onStreet} from './street-finish.ts'

const unit=new T.BoxGeometry()
const arrow=(path:number[][])=>{
  const shape=new T.Shape(path.map(([x,y])=>new T.Vector2(x,y)))
  return new T.ShapeGeometry(shape).rotateX(-Math.PI/2).rotateY(Math.PI)
}
const straight=arrow([[-.102,-1.75],[.102,-1.75],[.102,.34],[.53,.09],[0,1.75],[-.53,.09],[-.102,.34]])
const turn=arrow([[-.101,-.9],[.101,-.9],[.101,-.48],[.72,.19],[.72,-.19],[1.19,.87],[.21,.61],[.49,.38],[-.101,-.38]])
const diamond=(()=>{
  const path=(s:number)=>[[0,-1.97],[-.72,0],[0,1.97],[.72,0]].map(([x,y])=>new T.Vector2(x*s,y*s))
  const shape=new T.Shape(path(1))
  shape.holes.push(new T.Path(path(.78)))
  return new T.ShapeGeometry(shape).rotateX(-Math.PI/2)
})()

// The DEM is coarser than a carriageway. Account for the high side of a
// hillside and river-bank cuts. Use an isotropic sample at shared nodes so
// even across a change of heading the next segment starts at the same Y.
function roadLevel(land:SeoulLand,x:number,z:number,width:number,grove:Batch){
  const y=land.ground(x,z)
  if(width<6)return y+.16
  const r=width*.56+2.2
  const high=Math.max(y,land.ground(x-r,z),land.ground(x+r,z),land.ground(x,z-r),land.ground(x,z+r))
  const level=Math.min(y+3.4,high)+.29
  if(level>=6.21)return level
  // Only raise roads in a rendered river rectangle. Reclaimed land in
  // Incheon can be below the Han waterline without touching any river.
  for(const [start,end] of grove.course.track.water??[]){
    const p=grove.course.frame((start+end)/2)
    const dx=x-p.x,dz=z-p.z
    if(Math.abs(dx*p.dx+dz*p.dz)<(end-start)/2+550&&Math.abs(dz*p.dx-dx*p.dz)<1800)
      return Math.max(level,Math.min(6.21,grove.course.frame(start).y-2.34,grove.course.frame(end).y-2.34))
  }
  return level
}

// OSM 315423463/1506939316 (Ichon-ro) and 315423445 (Noryangjin-ro
// 17-gil). The DEM contains the rail cut. The generic 3.8 m lift leaves
// gaps when the centre segments are rejected by railway clearance.
// Estimate a shared deck height above the portals and taper to road grade
// using the existing ramp weights at each node, even across tile borders.
export function hanOverpass(c:Course,x:number,z:number,lift:number){
  // The road curves around the west corner of Yeongdeungpo station.
  // The ordinary 3.8 m uplift would send cars through the low islands.
  // Follow the two approach spans out to where the divided roads meet.
  if(lift&&x>=-6639&&x<=-6163&&z>=5625&&z<=5762&&c.line.code.startsWith('K1')){
    const level=25.9-.052*Math.max(0,x+6236,-6457-x)
    if(level>19.2)return level
  }
  const h=c.track.han
  if(!h||!lift)return
  // Start the descent beyond the outer running tracks, while still
  // on the long approach spans. Horizontal distances are map estimates.
  if(x>=-1840&&x<=-1680&&z>=4522&&z<=4658)
    return c.frame(h.north-c.dir*177).y+9.6-.14*Math.max(0,-1808-x,x+1751)
  if(x>=-3018&&x<=-2787&&z>=5603&&z<=5737)
    return c.frame(h.south+c.dir*350).y+9.6-.14*Math.max(0,-2960-x,x+2891)
}

type Roads=Record<string,number[][]>
const surveyed=new WeakMap<number[][],number[][]>()
function corrected(rows:number[][]){
  let result=surveyed.get(rows)
  if(!result){result=surveyRoads(rows);surveyed.set(rows,result)}
  return result
}
// A stop can sit on the other side of a 250 m cell boundary from the
// road midpoint. Compare all neighbouring segments before choosing a tile.
const berths=new WeakMap<Roads,Map<BusStop,Berth|null>>()
export function roadStops(rows:number[][],roads:Roads){
  const found=new Map<number[],Berth[]>()
  let matches=berths.get(roads)
  if(!matches){matches=new Map();berths.set(roads,matches)}
  for(const row of corrected(rows)){
    const [x,z,u,v,width,bridge,,,freeway]=row
    if(width<6||bridge||freeway)continue
    const radius=Math.hypot((u-x)*.5,(v-z)*.5,width*.5+7)
    for(const stop of nearbyBusStops((x+u)*.5,(z+v)*.5,radius)){
      if(!matches.has(stop)){
        const candidates:number[][]=[]
        for(let i=Math.floor((stop.x-50)/250);i<=Math.floor((stop.x+50)/250);i++){
          for(let j=Math.floor((stop.z-50)/250);j<=Math.floor((stop.z+50)/250);j++){
            const tile=roads[i+','+j]
            if(tile)candidates.push(...corrected(tile))
          }
        }
        matches.set(stop,busBerth(stop,candidates)??null)
      }
      const berth=matches.get(stop)
      if(berth?.row!==row)continue
      const list=found.get(row)??[]
      if(list.some(r=>r.sign===berth.sign&&Math.abs(r.t-berth.t)<(r.span+berth.span)*.5+2))continue
      list.push(berth)
      found.set(row,list)
    }
  }
  return found
}

export class RoadTile{
  private rows:number[][]
  private signs:StreetSigns
  readonly pavement:Batch
  readonly street:Batch
  readonly traffic:TrafficLane[]=[]
  constructor(b:Batch,rows:number[][],land:SeoulLand,clearance:Clearance,scene:T.Scene,roads?:Roads){
    const stops=roads&&roadStops(rows,roads)
    rows=corrected(rows)
    this.rows=rows
    streetMaterials(b.kit)
    this.signs=new StreetSigns(b.kit)
    indexStreets(b.kit,rows)
    this.pavement=new Batch(b.course,b.kit,'Asphalt')
    this.street=new Batch(b.course,b.kit,'Street fixtures')
    for(const row of rows)this.segment(b,row,land,clearance,stops?.get(row))
    scene.add(this.pavement.finish().group,this.street.finish().group)
    for(const group of [this.pavement.group,this.street.group])group.traverse(o=>o.castShadow=false)
  }
  private segment(grove:Batch,row:number[],land:SeoulLand,clearance:Clearance,stops?:Berth[]){
    // See scripts/seoul/roads.py. Columns 14–15 are optional
    // approach/deck lifts in decimetres. Turns are signed centiradians.
    const [x,z,u,v,width,bridge,forward,back,freeway,salt,chain,crossing,begin=0,end=0,lift=0,rise=0]=row
    const length=Math.hypot(u-x,v-z)
    if(length<1)return
    const dx=(u-x)/length,dz=(v-z)/length,cx=(x+u)*.5,cz=(z+v)*.5
    const startDeck=hanOverpass(grove.course,x,z,lift),endDeck=hanOverpass(grove.course,u,v,rise)
    const overpass=bridge&&startDeck!==undefined&&endDeck!==undefined
    const fromLevel=roadLevel(land,x,z,width,grove),toLevel=roadLevel(land,u,v,width,grove)
    const upper=cheongdamRoad(grove.course,row,x,z,fromLevel+lift*.1)
    const a=upper??(startDeck===undefined?fromLevel+lift*.1:T.MathUtils.lerp(fromLevel,startDeck,lift/38))
    const b=cheongdamRoad(grove.course,row,u,v,toLevel+rise*.1)??
      (endDeck===undefined?toLevel+rise*.1:T.MathUtils.lerp(toLevel,endDeck,rise/38))
    const h=(a+b)*.5,yaw=Math.atan2(dx,dz)
    if(!bridge&&!freeway&&h<6.3&&land.water(cx,cz))return
    const roof=clearance.floor(cx,cz,width,length,-yaw)
    if(roof>h&&roof<h+9.1)return
    const entry=begin*.01,exit=end*.01
    const left=new T.Vector3(dz,0,-dx)
    const dir=new T.Vector3(u-x,b-a,v-z).normalize()
    const vertical=new T.Vector3().crossVectors(dir,left)
    const rot=new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(left,vertical,dir))
    const mat=new T.Matrix4(),scale=new T.Vector3()
    const at=(t:number,q:number,y:number)=>new T.Vector3(x+dx*t-dz*q,a+t/length*(b-a)+y,z+dz*t+dx*q)
    const strip=(q:number,y:number,w:number,d:number,col:number,lo=0,hi=length,batch=this.street,material='base')=>{
      if(hi-lo<.03)return
      const p=at((lo+hi)*.5,q,y)
      mat.compose(p,rot,scale.set(w,d,(hi-lo)*Math.hypot(1,(b-a)/length)))
      batch.add(unit,material,mat,col)
    }
    const overlap=.21+Math.min(width*(overpass?.4:.22),width*.5*Math.max(Math.abs(Math.tan(entry/2)),Math.abs(Math.tan(exit/2))))
    const base=bridge?.7:Math.max(.7,h-land.ground(cx,cz)+.9)
    strip(0,-base*.5,width,base,bridge?0xe2e6e8:0xe6e6e5,-overlap,length+overlap,this.pavement,asphalt)
    if(width<6)return
    const firstLane=this.traffic.length
    if(row.length>=12&&Math.abs(a-b)<length*.19&&land.ground(cx,cz)<h+.12){
      this.traffic.push(...lanes({x,z,a,b,length,dx,dz,width,forward,back,freeway:!!freeway,
        salt,entry,exit,offset:chain*.1}))
    }
    if(upper!==undefined){
      // Half of the 27 m box-girder deck. Both carriageways are one-way.
      // Tie the two soffits across the gap left by the lane-only map.
      strip(-1.3,-.84,13.5,.58,0x7e8783,-overlap,length+overlap)
      for(const q of [-5.5,-1.3,3.4]){
        strip(q,-1.36,1.55,.8,0x50615d,-overlap,length+overlap)
        strip(q,-1.8,1.8,.1,0x667774,-overlap,length+overlap)
      }
    }
    if(overpass){
      for(const q of [-width*.35,0,width*.35]){
        strip(q,-1.11,.47,.91,0x4f615b,-overlap,length+overlap)
        strip(q,-1.57,.77,.12,0x627770,-overlap,length+overlap)
      }
      // Place the cap on the nearest free part of this span. A long
      // diagonal span can cross several of the six running lines.
      for(const t of [.5,.18,.82]){
        const p=at(t*length,0,0)
        // Leave the rail fan clear, including the conventional lines
        // beyond the player's own clearance envelope.
        if(p.x>-6460&&p.x<-6225&&p.z>5640&&p.z<5690&&grove.course.line.code.startsWith('K1'))continue
        if(clearance.floor(p.x,p.z,width,5,-yaw)!==-Infinity)continue
        const foot=Math.min(p.y-3,land.ground(p.x,p.z)-1)
        this.pavement.block('cement',p.x,p.y-1.95,p.z,width-.46,.74,3.4,0x898880,yaw)
        this.pavement.block('cement',p.x,(p.y-2.22+foot)/2,p.z,width*.58,p.y-2.22-foot,1.99,0x999994,yaw)
        break
      }
    }else if(bridge&&length>12&&(upper===undefined||cz<3900||cz>4780)){
      const foot=Math.min(a,b,land.ground(cx,cz))
      if(h>foot+.79&&roof===-Infinity)
        this.pavement.block('base',cx,(h+foot-1)*.5,cz,width*.58,h-foot+.4,1.85,0xa29e95,yaw)
    }
    const n=forward+back,pitch=(width-.62)/n,divided=!!row[24]
    // Roads.py retains the measured OSM crossing nodes and turn lane tags.
    // Clip curbs at intersecting roads instead of blocking the side street.
    const [start=0,stop=0,centre=0,speed=0,turns=0,busLane=0]=row.slice(16,22)
    const from=start*.1,to=length-stop*.1
    const crossingAt=centre*.1
    const pedestrian=crossing>0&&crossingAt>2.5
    const limit=pedestrian?Math.min(to,crossingAt-2.37):to
    for(let i=firstLane;i<this.traffic.length;i++){
      const lane=this.traffic[i]
      if(busLane===2)lane.bus=lane.lane===forward-1
      if(speed)lane.speed=Math.min(lane.speed,speed/3.6)
      if(!freeway&&!bridge&&!pedestrian&&width>=7){
        if(lane.sign>0&&stop>=38)lane.stop=lane.offset+to-1.12
        if(lane.sign<0&&start>=38)lane.stop=lane.offset+from+1.12
      }
    }
    const white=0xeae9df,yellow=0xe6ac27
    const paint=(q:number,y:number,w:number,color:number,lo=from,hi=limit)=>{
      if(hi-lo<.115)return
      mat.compose(at((lo+hi)*.5,q,y),rot,scale.set(w,1,(hi-lo)*Math.hypot(1,(b-a)/length)))
      this.street.add(marking,painted,mat,color)
    }
    for(let i=1;i<n;i++){
      const q=(width-.62)*.5-i*pitch
      if(i===forward){
        if(width>=10){
          const hatched=pedestrian&&width>=14&&limit-from>13
          const gap=hatched?.283:.113
          for(const s of [-1,1])paint(q+s*gap,.029,.132,yellow)
          if(hatched){
            const skew=rot.clone().multiply(new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),.68))
            for(let d=limit-2;d>from+.57;d-=1.24){
              mat.compose(at(d,q,.031),skew,scale.set(.124,1,.87))
              this.street.add(marking,painted,mat,yellow)
            }
          }
        }else paint(q,.029,.146,yellow)
      }else if(busLane&&i===(busLane===2?n-1:1)){
        for(const s of [-1,1])paint(q+s*.128,.03,.138,0x288ada)
      }else{
        const period=freeway?12:8,phase=-((chain*.1)%period)
        const solid=pedestrian&&i<forward?Math.max(from,limit-10.8):limit
        for(let t=phase;t<solid;t+=period)
          paint(q,.028,.134,white,Math.max(from,t),Math.min(solid,t+period*.45))
        if(solid<limit)paint(q,.028,.136,white,solid,limit-1.4)
      }
    }
    const seed=random(x*15471+z*671)
    const clear=(point:T.Vector3,gap:number)=>!onStreet(this.street.kit,point.x,point.z,gap)&&!land.onTrack(point.x,point.z,gap*2+1,gap*2+1,0)
    const roadName=String(row[22]??'')
    // Several OSM ways have the Korean name duplicated in name:en.
    const english=String(row[23]??'')===roadName?'':String(row[23]??'')
    const atCrossing=pedestrian||stop>27
    const block=(pos:T.Vector3,w:number,h:number,d:number,color:number,key='base')=>{
      this.street.block(key,pos.x,pos.y,pos.z,w,h,d,color,yaw)
    }
    for(const sign of [1,-1]){
      const edge=sign*width*.5
      const side=width>=10?2.56:1.64
      paint(edge-sign*.32,.027,.133,bridge||freeway?white:yellow)
      if(divided&&sign<0&&!bridge&&!freeway){
        strip(edge,.136,.365,.34,0x98988e,from,to)
        if(width>=11)strip(edge,.51,.125,.24,0x656e72,from,to)
        continue
      }
      if(bridge||freeway){
        strip(edge-sign*.12,.38,.28,.86,0x93948f)
        strip(edge-sign*.12,.87,.13,.14,0xb8bcb8)
      }else{
        strip(edge+sign*(side*.5+.1),-.19,side,.65,0xffffff,from,to,this.street,sidewalk)
        strip(edge+sign*.075,.07,.198,.236,0xc6c4bd,from,to)
        if(side>2&&to-from>3){
          strip(edge+sign*1.61,.14,.27,.016,0xd4a545,from,to)
          for(let d=from+3.75;d<to-1.25;d+=9.1){
            // Cast-iron storm grates lie at the gutter, outside the edge stripe.
            paint(edge-sign*.168,.031,.205,0x303034,d-.336,d+.336)
            for(const dt of [-.24,-.079,.079,.24])
              paint(edge-sign*.166,.034,.213,0x626368,d+dt-.028,d+dt+.028)
          }
        }
        if(pedestrian){
          const p=at(crossingAt,edge+sign*.78,.11)
          if(clear(p,.35)){
            strip(edge+.76*sign,-.18,1.59,.44,0xbcbcb3,crossingAt-2.09,crossingAt+2.09)
            strip(edge+.66*sign,.154,.56,.031,0xecbb32,crossingAt-1.78,crossingAt+1.78)
            if(side>2)strip(edge+1.24*sign,.155,.68,.024,0xd5a536,crossingAt-.14,crossingAt+.14)
            for(const s of [-1,1]){
              const q=p.clone().addScaledVector(dir,1.63*s)
              q.y+=.33
              block(q,.147,.91,.147,0x393c3d)
              q.y+=.231
              block(q,.16,.092,.16,0xeeb839)
            }
          }
        }
      }
      if(roof!==-Infinity)continue
      // Keep both the curb and rear shelter posts clear of adjacent roads.
      const placed=stops?.filter(stop=>{
        if(stop.sign!==sign||Math.abs(a-b)>length*.065)return false
        const half=Math.max(.77,stop.span*.5)
        for(const d of [stop.t-half,stop.t,stop.t+half]){
          for(const offset of stop.span?[.78,2.28]:[.77]){
            const p=at(d,edge+sign*offset,.135)
            if(!clear(p,.5)||land.water(p.x,p.z)||land.ground(p.x,p.z)>p.y+.13)return false
          }
        }
        if(stop.span){
          // Widen the paving behind the posts, leaving the tactile line clear.
          strip(edge+sign*2.79,-.19,.3,.65,0xffffff,stop.t-half-.67,stop.t+half+.67,this.street,sidewalk)
        }
        shelter(this.street,this.signs,stop,at,yaw)
        return true
      })
      const occupied=(d:number,r:number)=>placed?.some(stop=>Math.abs(d-stop.t)<Math.max(.77,stop.span*.5)+r)
      if(to-from<9)continue
      const blocked=(d:number)=>occupied(d,1.2)||pedestrian&&Math.abs(d-crossingAt)<2.65
      let t=from+(to-from)*(atCrossing?.72:.52)
      if(blocked(t))t=blocked(from+2.4)?to-2.4:from+2.4
      const outside=edge+sign*(bridge||freeway?-.12:.87)
      const p=at(t,outside,.065)
      const lamp=(to-from>18||!!roadName)&&sign>0
      if(lamp&&!blocked(t)&&(bridge||freeway||clear(p,.33)))
        streetLamp(this.street,this.signs,{at,rot,t,edge,outside,width,yaw,roadName,english,atCrossing,
          speed:speed&&speed<=90&&chain<100?speed:0,express:!!(bridge||freeway)})
      if(!bridge&&!freeway&&to-from>14){
        for(let u=from+4.6;u<to-2;u+=9.2+seed()*4.6){
          const p=at(u,edge+sign*(side+.85),0)
          if(Math.abs(t-u)<1.99||occupied(u,2.45)||!clear(p,2.1)||land.water(p.x,p.z))continue
          const y=land.ground(p.x,p.z)
          if(Math.abs(y-p.y)>2.1)continue
          tree(grove,p.x,y,p.z,4.7+seed()*4.1,seed)
          if(seed()>.53){
            const other=at(u+1.76,edge+sign*(side+.64),0)
            if(clear(other,1.43))tree(grove,other.x,land.ground(other.x,other.z),other.z,1.32+seed()*.74,seed,3.6,true)
          }
        }
      }
    }
    // Guro Health Center crossing: white diamonds, arrows, conspicuous
    // transverse stop lines, and yellow tactile paving behind the kerb.
    // https://go.seoul.co.kr/news/newsView.php?id=20251128500175
    if(pedestrian){
      if(firstLane<this.traffic.length&&roof===-Infinity){
        const point=at(crossingAt,0,0)
        const signal={x:point.x,y:point.y,z:point.z,dx,dz,width,forward,back,divided,grade:(b-a)/length,
          axis:Number(Math.abs(dx)<Math.abs(dz)),visible:this.street.group}
        fixtures(this.street,signal)
        for(let k=firstLane;k<this.traffic.length;k++){
          const lane=this.traffic[k]
          lane.crossing=signal
          lane.stop=lane.offset+(lane.sign>0?limit-1.96:crossingAt+4.02)
        }
        if(back)paint(-(width-.62)*.5+back*pitch*.5,.061,back*pitch,white,crossingAt+3.38,crossingAt+3.81)
      }
      for(let q=-width*.5+.67;q<width*.5-.4;q+=.9)
        paint(q,.063,.478,white,crossingAt-1.99,crossingAt+1.99)
      paint((width-.62)*.5-forward*pitch*.5,.06,forward*pitch,white,limit-1.64,limit-1.22)
    }else if(stop>=38&&forward&&to-from>2&&!freeway&&!bridge){
      paint((width-.62)*.5-forward*pitch*.5,.06,forward*pitch,white,to-.94,to-.55)
    }
    if((start===27||start>=38)&&back)paint(-(width-.62)*.5+back*pitch*.5,.059,back*pitch,white,from+.66,from+1.06)
    if(!bridge&&!freeway&&(atCrossing||turns||limit-from>29&&chain%1211<290)){
      for(let i=0;i<forward;i++){
        const q=(width-.62)*.5-(i+.5)*pitch
        const symbol=(shape:T.BufferGeometry,t:number,side=1)=>{
          mat.compose(at(t,q,.052),rot,scale.set(side,1,1))
          this.street.add(shape,painted,mat,white)
        }
        const routes=(turns>>>(i*3))&7
        if(limit-from>9){
          if(!routes||routes&2)symbol(straight,limit-5.2)
          if(routes&1)symbol(turn,limit-5.45,-1)
          if(routes&4)symbol(turn,limit-5.45)
        }
        if(pedestrian&&limit-from>18)symbol(diamond,limit-14)
        const busOnly=busLane&&i===(busLane===2?forward-1:0)
        if(limit-from>(pedestrian?25:17)&&(busOnly||speed&&speed<=80&&chain%1633<625)){
          const t=limit-(pedestrian?21:12)
          mat.compose(at(t,q,.051),rot,scale.set(busOnly?-2.52:-1.78,1,busOnly?-1.34:-3.21))
          this.signs.surface(this.street,busOnly?'bus':'limit|'+speed,mat)
        }
      }
    }
  }
  dispose(){
    indexStreets(this.street.kit,this.rows,true)
    this.signs.dispose()
    this.pavement.dispose();this.street.dispose()
  }
}
