import * as T from 'three'
import {aspect,phase,walkStart,walkEnd,type Crossing} from './road-flow.ts'
import type {Batch} from './geometry.ts'

const cream=0xe5e2d6,casing=0x22282a
const curb=(c:Crossing,sign:number)=>sign*(c.width*.5+(sign<0&&c.divided?.12:.62))
const centre=(c:Crossing,sign:number)=>sign*(c.width-.62)*.5*(1-(sign>0?c.forward:c.back)/(c.forward+c.back))
// Three horizontal lenses facing upstream. The opposite pavement carries
// its own pedestrian signal at eye level and a yellow call button.
export function fixtures(b:Batch,c:Crossing){
  const {x,y,z,dx,dz}=c,yaw=Math.atan2(dx,dz)
  const block=(s:number,q:number,h:number,w:number,r:number,d:number,color:number)=>{
    b.block('base',x+dx*s-dz*q,y+h,z+dz*s+dx*q,w,r,d,color,yaw)
  }
  for(const sign of [1,-1]){
    const q=curb(c,sign),s=sign*2.54
    if(sign>0?c.forward:c.back){
      const target=centre(c,sign)
      block(s,q,3.22,.17,6.45,.17,0x8b9392)
      block(s,q,.52,.29,1.06,.29,0x62686a)
      block(s,(q+target)*.5-sign*.65,6.17,Math.abs(q-target)+1.48,.14,.14,0x8c9091)
      block(s,target,5.96,.093,.52,.086,casing)
      block(s,target,5.66,1.51,.53,.25,casing)
      for(const i of [-1,0,1])block(s-sign*.21,target+i*.469,5.84,.404,.072,.32,0x181d22)
    }else block(s,q,1.51,.1,3.02,.1,0x828684)
    block(s,q-sign*.21,2.41,.25,.89,.46,casing)
    block(s,q-sign*.135,1.06,.16,.33,.17,0xe4bc38)
  }
}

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
  const oneWay=[...points].filter(c=>c.forward&&!c.back)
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
export class RoadCrossings{
  private lights=new T.InstancedMesh(new T.SphereGeometry(.155,9,6),new T.MeshBasicMaterial(),660)
  private walkers=new T.InstancedMesh(new T.CylinderGeometry(.426,.49,1,7),new T.MeshStandardMaterial({roughness:.85}),4800)
  private shape=new T.Object3D()
  private color=new T.Color()
  private points=new Set<Crossing>()
  private pairs=new Map<Crossing,Crossing>()
  private last=NaN
  private enabled=false
  constructor(scene:T.Scene){
    for(const m of [this.lights,this.walkers]){
      m.count=0;m.visible=false;m.frustumCulled=false;m.instanceMatrix.setUsage(T.DynamicDrawUsage)
      scene.add(m)
    }
    this.lights.name='Road signals'
    this.walkers.name='Crosswalk pedestrians'
  }
  index(rows:Iterable<{crossing?:Crossing}[]>){
    this.points.clear()
    for(const tile of rows)for(const lane of tile)if(lane.crossing)this.points.add(lane.crossing)
    this.pairs=crossingPairs(this.points)
    this.last=NaN
  }
  update(x:number,z:number,time:number){
    const enabled=!!this.points.values().next().value?.visible.visible
    if(enabled===this.enabled&&(!enabled||this.last===time))return
    this.enabled=enabled;this.last=time
    this.lights.count=this.walkers.count=0
    const tick=phase(time),green=tick>=walkStart&&tick<walkEnd
    for(const c of this.points){
      const dist=(x-c.x)**2+(z-c.z)**2
      if(dist>380**2||!c.visible.visible)continue
      const {dx,dz}=c,yaw=Math.atan2(dx,dz)
      let pose:ReturnType<typeof walkerLocation>
      const draw=(s:number,q:number,y:number,w:number,h:number,d:number,col:number,light=false,tilt=0)=>{
        const m=light?this.lights:this.walkers
        if(m.count>=m.instanceMatrix.count)return
        const angle=!light&&pose?pose.yaw:yaw
        if(!light&&pose){
          const cs=Math.cos(angle),sn=Math.sin(angle)
          this.shape.position.set(pose.x+sn*s-cs*q,pose.y+y,pose.z+cs*s+sn*q)
        }else this.shape.position.set(c.x+dx*s-dz*q,c.y+y,c.z+dz*s+dx*q)
        this.shape.scale.set(w,h,d)
        this.shape.rotation.set(0,angle,tilt,'YXZ')
        this.shape.updateMatrix()
        m.setMatrixAt(m.count,this.shape.matrix)
        this.color.setHex(col)
        if(light)this.color.multiplyScalar(2.7)
        m.setColorAt(m.count++,this.color)
      }
      for(const sign of [1,-1]){
        const s=sign*2.54
        if(sign>0?c.forward:c.back){
          const light=aspect(time,c.axis)
          const i=light==='red'?-1:light==='amber'?0:1
          draw(s-sign*.153,centre(c,sign)+sign*i*.469,5.63,1,1,.32,i===0?0xffae1d:i<0?0xff2009:0x00e770,true)
        }
        if(dist>205**2)continue
        if(!green||tick<walkEnd-6||tick%1<.53)
          draw(s,curb(c,sign)-sign*.347,green?2.2:2.6,.34,.92,.92,green?0x15f686:0xeb2017,true)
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
    for(const m of [this.lights,this.walkers]){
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
    for(const m of [this.lights,this.walkers]){
      m.removeFromParent();m.geometry.dispose();m.material.dispose();m.dispose()
    }
    this.points.clear();this.pairs.clear()
  }
}
