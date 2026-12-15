import * as T from 'three'
import {aspect,phase,cycle,walkStart,walkEnd,type Crossing} from './road-flow.ts'
import {countdown,signalLayout,signalKey,headHeight,lensPitch,type SignalSite as Site} from './street-signals.ts'
export {fixtures} from './street-signals.ts'

const cream=0xe5e2d6
// Wait on the footway, cross with an individual stride, and walk away
// along the opposite footway. The final walkers clear before traffic moves.
export function walking(time:number,width:number,id:number){
  const t=phase(time),depart=walkStart+.55+id*.74
  const distance=width+1.72
  const speed=Math.max(distance/(walkEnd-depart-.57),1.19+id*.11)
  const travel=Math.min(distance,Math.max(0,(t-depart)*speed))
  const active=t>walkStart-18-id*5&&t<depart+distance/speed+5
  const along=Math.min(0,t-walkStart+6+id*3)+Math.max(0,t-depart-distance/speed)
  return {active,q:distance*.5-travel,s:along*.92,walk:travel>0&&travel<distance||along!==0}
}

// OSM represents busier streets as two one-way carriageways. A short
// median is a connection between two zebra crossings, not a footway.
export function crossingPairs(points:Iterable<Crossing>){
  const result=new Map<Crossing,Crossing>()
  const oneWay=[...points].filter((c:Site)=>c.forward&&!c.back&&c.control!=='junction')
  for(const c of oneWay){
    if(result.has(c))continue
    let distance=Infinity,partner:Crossing|undefined
    for(const p of oneWay){
      if(result.has(p)||Math.abs(c.y-p.y)>1.25||c.dx*p.dx+c.dz*p.dz>-.985)continue
      const x=p.x-c.x,z=p.z-c.z
      const median=c.dz*x-c.dx*z-(c.width+p.width)*.5
      const along=Math.abs(c.dx*x+c.dz*z)
      if(median<-.8||median>3.3||along>4.4)continue
      const score=along+Math.abs(median)
      if(score>=distance)continue
      distance=score;partner=p
    }
    if(partner){
      result.set(c,partner);result.set(partner,c)
      partner.axis=c.axis
    }
  }
  return result
}

export function walkerLocation(c:Crossing,next:Crossing|undefined,time:number,id:number,sign:number){
  const other=next?.width??0
  const a=c.width*.5+.86
  // At skewed crossings the two centre lines are offset along the road.
  // Traverse those few metres on the refuge, not across the traffic lanes.
  const s=sign*(.4+id*.55)
  const xa=c.x+c.dx*s+c.dz*c.width*.5,za=c.z+c.dz*s-c.dx*c.width*.5
  const xb=next?next.x-next.dx*s+next.dz*other*.5:xa
  const zb=next?next.z-next.dz*s-next.dx*other*.5:za
  const gap=Math.hypot(xb-xa,zb-za)
  const width=c.width+other+gap
  const step=walking(time,width,id)
  if(!step.active)return
  const d=width*.5+.86-step.q
  const along=s+sign*step.s
  const curb=d<.83||d>width+.89
  const extra=curb?.132:.055
  if(next&&d>a+c.width*.5&&d<a+c.width*.5+gap){
    const t=(d-a-c.width*.5)/gap
    return {x:xa+(xb-xa)*t,z:za+(zb-za)*t,y:(c.y+c.grade*s)*(1-t)+(next.y-next.grade*s)*t+.15,
      yaw:Math.atan2(zb-za,xa-xb),walk:true}
  }
  const second=next&&d>=a+c.width*.5+gap
  const leg=second?next:c
  const q=second?d-width-.86+other*.5:sign*(a-d)
  const lateral=second?-along:along
  const yaw=Math.atan2(c.dx,c.dz)
  return {x:leg.x+leg.dx*lateral-leg.dz*q,z:leg.z+leg.dz*lateral+leg.dx*q,
    y:leg.y+leg.grade*lateral+extra,yaw:yaw+(step.s?sign*Math.PI/2:sign>0?0:Math.PI),walk:step.walk}
}

const coats=[0x313341,0xe3d9cd,0x637999,0x944b32,0x98795a,0x293746]
// Seoul's stacked red and green pedestrian figures with a two-digit
// display below them. The wide-road model follows the city pilot photos
// (mediahub.seoul.go.kr/archives/2013423), not a surveyed device inventory.
const digits=[63,6,91,79,102,109,125,7,127,111]
export function secondsLeft(t:number){
  const k=phase(t)
  return Math.ceil(k<walkStart?walkStart-k:k<walkEnd?walkEnd-k:cycle+walkStart-k)
}
export class RoadCrossings{
  private lights=new T.InstancedMesh(new T.CylinderGeometry(.157,.157,.085,18).rotateX(Math.PI/2),new T.MeshBasicMaterial(),1200)
  private leds=new T.InstancedMesh(new T.BoxGeometry(),new T.MeshBasicMaterial(),5000)
  private walkers=new T.InstancedMesh(new T.CylinderGeometry(.426,.49,1,7),new T.MeshStandardMaterial({roughness:.85}),4800)
  private shape=new T.Object3D()
  private color=new T.Color()
  private points=new Set<Site>()
  private pairs=new Map<Crossing,Crossing>()
  private last=NaN
  private enabled=false
  constructor(scene:T.Scene){
    for(const m of [this.lights,this.leds,this.walkers]){
      m.count=0;m.visible=false;m.frustumCulled=false;m.instanceMatrix.setUsage(T.DynamicDrawUsage)
      scene.add(m)
    }
    this.lights.name='Road signals'
    this.leds.name='Pedestrian signals'
    this.walkers.name='Crosswalk pedestrians'
  }
  index(rows:Iterable<{crossing?:Crossing}[]>){
    this.points.clear()
    const seen=new Set<string>()
    for(const tile of rows)for(const {crossing:c} of tile){
      if(!c||this.points.has(c)||!signalLayout(c).length)continue
      const key=signalKey(c)
      if(!seen.has(key)){this.points.add(c);seen.add(key)}
    }
    this.pairs=crossingPairs(this.points)
    this.last=NaN
  }
  update(x:number,z:number,time:number){
    const enabled=!!this.points.values().next().value?.visible.visible
    if(enabled===this.enabled&&(!enabled||this.last===time))return
    this.enabled=enabled;this.last=time
    this.lights.count=this.leds.count=this.walkers.count=0
    const tick=phase(time),green=tick>=walkStart&&tick<walkEnd
    for(const c of this.points){
      const dist=(x-c.x)**2+(z-c.z)**2
      if(!c.visible.visible)continue
      const {dx,dz}=c,yaw=Math.atan2(dx,dz)
      let pose:ReturnType<typeof walkerLocation>
      const draw=(s:number,q:number,y:number,w:number,h:number,d:number,col:number,light=false,tilt=0)=>{
        const m=light?this.lights:this.walkers
        if(m.count>=m.instanceMatrix.count)return
        const angle=!light&&pose?pose.yaw:yaw
        if(!light&&pose){
          const cs=Math.cos(angle),sn=Math.sin(angle)
          this.shape.position.set(pose.x+sn*s-cs*q,pose.y+y,pose.z+cs*s+sn*q)
        }else this.shape.position.set(c.x+dx*s-dz*q,c.y+y+c.grade*s,c.z+dz*s+dx*q)
        this.shape.scale.set(w,h,d)
        this.shape.rotation.set(0,angle,tilt,'YXZ')
        this.shape.updateMatrix()
        m.setMatrixAt(m.count,this.shape.matrix)
        this.color.setHex(col)
        if(light)this.color.multiplyScalar(2.7)
        m.setColorAt(m.count++,this.color)
      }
      const light=aspect(time,c.axis)
      for(const {sign,s,heads,arrow,q:kerb} of signalLayout(c)){
        const base=c.y+c.grade*s
        for(const r of heads){
          const i=light==='red'?0:light==='amber'?1:arrow?3:2
          const target=r+sign*(i-(arrow?1.5:1))*lensPitch
          draw(s-sign*.176,target,headHeight+sign*.176*c.grade,1,1,.24,
            light==='amber'?0xffae1d:light==='red'?0xff2009:0x00e770,true)
          // The game has a shared through/left movement. Do not invent
          // an extra green phase that the traffic simulation cannot follow.
          if(arrow&&light==='green'){
            const m=this.leds
            this.color.setHex(0x00eb77).multiplyScalar(2.75)
            for(const wing of [0,-1,1]){
              if(m.count>=m.instanceMatrix.count)break
              const q=r+sign*(lensPitch*.5-(wing?.061:0)),t=s-sign*.176
              this.shape.position.set(c.x+dx*t-dz*q,base+headHeight+wing*.043,c.z+dz*t+dx*q)
              this.shape.scale.set(wing?.134:.241,.039,.013)
              this.shape.rotation.set(0,yaw,-wing*sign*.768,'YXZ')
              this.shape.updateMatrix()
              m.setMatrixAt(m.count,this.shape.matrix)
              m.setColorAt(m.count++,this.color)
            }
          }
        }
        if(dist>205**2||c.control==='junction')continue
        const q=kerb-sign*.365
        this.color.setHex(green?0x15f686:0xeb2017).multiplyScalar(2.65)
        // Seoul smart crossings repeat the pedestrian phase in the paving.
        // https://mediahub.seoul.go.kr/archives/2000416
        // Use wide marked crossings as a proxy. Leave the median free.
        if(c.control==='signal'&&c.width>=14&&!(sign<0&&c.divided)&&dist<150**2){
          const m=this.leds,r=sign*(c.width*.5+.266)
          this.shape.rotation.set(-Math.atan(c.grade),yaw,0,'YXZ')
          this.shape.scale.set(.112,.022,.722)
          for(const t of [-1.14,-.38,.38,1.14]){
            if(m.count>=m.instanceMatrix.count)break
            this.shape.position.set(c.x+dx*t-dz*r,c.y+.168+c.grade*t,c.z+dz*t+dx*r)
            this.shape.updateMatrix()
            m.setMatrixAt(m.count,this.shape.matrix)
            m.setColorAt(m.count++,this.color)
          }
        }
        const led=(u:number,h:number,w:number,r:number,angle=0)=>{
          const m=this.leds
          if(m.count>=m.instanceMatrix.count)return
          const t=s-sign*u
          this.shape.position.set(c.x+dx*t-dz*q,base+h,c.z+dz*t+dx*q)
          this.shape.scale.set(.014,r,w)
          this.shape.rotation.set(-sign*angle,yaw,0,'YXZ')
          this.shape.updateMatrix()
          m.setMatrixAt(m.count,this.shape.matrix)
          m.setColorAt(m.count++,this.color)
        }
        if(!green||tick<walkEnd-6||tick%1<.53){
          const y=green?2.2:2.6
          led(green?.02:0,y+.115,.053,.052)
          led(0,y+.026,.061,.117,green?.17:0)
          for(const z of [-1,1]){
            led(z*(green?.067:.049),y+.026,.024,.115,-z*(green?.85:.18))
            led(z*(green?.047:.024),y-.083,.032,.135,-z*(green?.6:.16))
          }
        }
        if(countdown(c)&&dist<110**2){
          const n=secondsLeft(time)
          for(const j of [0,1]){
            if(!j&&n<10)continue
            const mask=digits[j?n%10:Math.floor(n/10)]
            const u=n<10?0:j?.079:-.079
            for(const [bit,y] of [[1,.122],[64,0],[8,-.122]])if(mask&bit)led(u,1.78+y,.115,.021)
            for(const [bit,x,y] of [[2,1,1],[4,1,-1],[16,-1,-1],[32,-1,1]])
              if(mask&bit)led(u+x*.056,1.78+y*.061,.019,.105)
          }
        }
        const next=this.pairs.get(c)
        if(next&&sign<0||!next&&c.divided)continue
        const seed=Math.abs(Math.round(c.x*137+c.z*31+sign*5))
        for(let id=0;id<1+seed%3;id++){
          pose=walkerLocation(c,next,time,id,sign)
          if(!pose)continue
          const stride=pose.walk?Math.cos(time*6.9+id*3)*.45:0
          const jacket=coats[(seed+id*7)%coats.length]
          const skin=id%2?0xc88b62:0xe2b58d
          const part=(d:number,a:number,h:number,w:number,v:number,l:number,col:number,tilt=0)=>
            draw(d,a,h,w,v,l,col,false,tilt)
          part(0,0,.99,.385,.659,.492,jacket)
          part(0,0,1.46,.251,.294,.268,skin)
          part(0,.013,1.586,.274,.145,.281,0x252325)
          part(0,.17,1.06,.14,.4,.32,0x393b3f)
          for(const side of [-1,1]){
            const swing=side*stride
            part(side*.101,swing*.32,.39,.13,.74,.158,0x262d39,swing)
            part(side*.101,swing*.63-.026,.065,.229,.104,.159,id===1?cream:0x28252a)
            part(side*.254,-swing*.24,1.036,.107,.526,.116,jacket,-swing)
          }
        }
      }
    }
    for(const m of [this.lights,this.leds,this.walkers]){
      m.visible=m.count>0
      if(!m.count)continue
      m.instanceMatrix.clearUpdateRanges()
      m.instanceMatrix.addUpdateRange(0,m.count*16)
      m.instanceMatrix.needsUpdate=true
      m.instanceColor!.clearUpdateRanges()
      m.instanceColor!.addUpdateRange(0,m.count*3)
      m.instanceColor!.needsUpdate=true
    }
  }
  dispose(){
    for(const m of [this.lights,this.leds,this.walkers]){
      m.removeFromParent();m.geometry.dispose();m.material.dispose();m.dispose()
    }
    this.points.clear();this.pairs.clear()
  }
}
