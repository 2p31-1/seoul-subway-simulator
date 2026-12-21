import * as T from 'three'
import {canvasMap,type Surfaces} from './materials.ts'
import {random} from './geometry.ts'
import type {Pose,Wreck} from './derailment.ts'
import {mix,smoothstep} from '../lines.ts'

// Sparks, dust, smoke and torn-off pieces. Everything is a function of the
// time since the derailment, so a paused or repeated moment looks the same.

type Spark={at:number;life:number;x:number;y:number;z:number;vx:number;vy:number;vz:number;floor:number}
type Puff={at:number;life:number;x:number;y:number;z:number;vx:number;vz:number;rise:number;from:number;to:number;spin:number;dark:number}
type Piece=Spark&{w:number;h:number;l:number;turn:number;axis:T.Vector3;color:T.Color}
const bands=8,sparkRoom=720,puffRoom=170,pieceRoom=110
const gravity=9.8
const dummy=new T.Object3D(),spot=new T.Vector3(),color=new T.Color(),forward=new T.Vector3(0,0,1)
const pose:Pose={position:new T.Vector3(),rotation:new T.Quaternion()}

export function effectMaterials(kit:Surfaces){
  if(kit.has('wreck-spark'))return
  kit.set('wreck-spark',new T.MeshBasicMaterial({color:new T.Color(5.2,3.1,1.1)}))
  const map=kit.keep(canvasMap(128,128,(c,w,h)=>{
    // A lumpy cloud without a hard edge.
    const rng=random(811)
    for(let i=0;i<26;i++){
      const a=rng()*Math.PI*2,r=rng()*27,x=w/2+Math.cos(a)*r,y=h/2+Math.sin(a)*r,s=17+rng()*17
      const g=c.createRadialGradient(x,y,0,x,y,s),shade=205+Math.floor(rng()*50)
      g.addColorStop(0,`rgba(${shade},${shade},${shade},.3)`);g.addColorStop(1,`rgba(${shade},${shade},${shade},0)`)
      c.fillStyle=g;c.fillRect(0,0,w,h)
    }
  }))
  for(let i=0;i<bands;i++)kit.set('wreck-dust-'+i,new T.MeshBasicMaterial({map,transparent:true,depthWrite:false,opacity:.8*((i+1)/bands)**1.35}))
}

export class WreckEffects {
  readonly group=new T.Group()
  private sparks:Spark[]=[]
  private puffs:Puff[]=[]
  private pieces:Piece[]=[]
  /** Where smoke keeps rising after everything has stopped. */
  private vents:T.Vector3[]=[]
  private spark:T.InstancedMesh
  private dust:T.InstancedMesh[]
  private piece:T.InstancedMesh
  constructor(kit:Surfaces,wreck:Wreck,count:number,length:number,width:number){
    effectMaterials(kit)
    const rng=random(4211),spread=()=>rng()*2-1
    const at=(car:number,t:number,x:number,y:number,z:number,out=new T.Vector3())=>{
      wreck.pose(car,t,width,pose)
      return out.set(x,y,z).applyQuaternion(pose.rotation).add(pose.position)
    }
    const speed=(car:number,t:number)=>{
      const a=at(car,t,0,1,0,new T.Vector3()),b=at(car,t+.1,0,1,0,new T.Vector3())
      return b.sub(a).multiplyScalar(10)
    }
    const burst=(t:number,p:T.Vector3,v:T.Vector3,force:number,n:number,floor:number)=>{
      for(let i=0;i<n;i++)this.sparks.push({at:t+rng()*.12,life:.35+rng()*.85,x:p.x+spread()*.5,y:p.y+rng()*.3,z:p.z+spread()*.5,
        vx:v.x*.7+spread()*(3+7*force),vy:1+rng()*(3+6*force),vz:v.z*.7+spread()*(3+7*force),floor})
    }
    const cloud=(t:number,p:T.Vector3,v:T.Vector3,size:number,dark:number)=>{
      this.puffs.push({at:t,life:2.6+rng()*2.6,x:p.x+spread()*1.2,y:p.y+.3+rng()*.6,z:p.z+spread()*1.2,
        vx:v.x*.34+spread(),vz:v.z*.34+spread(),rise:.45+rng()*.8,from:.7+rng()*.5,to:size*(2.7+rng()*2.4),spin:rng()*6.3,dark})
    }
    for(const hit of wreck.impacts){
      const v=speed(hit.car,hit.at),low=hit.kind==='derail'||hit.kind==='fall'
      const z=hit.kind==='break'?wreck.broken===hit.car?0:length/2:(hit.kind==='crash'?-1:rng()>.5?1:-1)*length/2
      const p=at(hit.car,hit.at,spread()*width*.4,low?.25:.9+rng()*1.4,z)
      const floor=at(hit.car,hit.at,0,-.1,0).y
      burst(hit.at,p,v,hit.force,Math.round(6+22*hit.force),floor)
      for(let i=0;i<2+Math.round(4*hit.force);i++)cloud(hit.at+i*.05,p,v,.9+hit.force*.9,hit.kind==='break'?.55:.1*rng())
      if(hit.kind==='derail'||hit.force<.3)continue
      // Panels, brackets and glass.
      for(let i=0;i<Math.round(3+9*hit.force)&&this.pieces.length<pieceRoom;i++){
        const flat=rng()<.55,pane=rng()<.3
        this.pieces.push({at:hit.at,life:0,x:p.x+spread(),y:p.y+rng(),z:p.z+spread(),
          vx:v.x*.5+spread()*(2+4*hit.force),vy:2+rng()*(2+4*hit.force),vz:v.z*.5+spread()*(2+4*hit.force),floor:floor+.03,
          w:flat?.3+rng()*.9:.06+rng()*.1,h:flat?.02:.05+rng()*.08,l:.3+rng()*(flat?1.1:1.5),
          turn:2+rng()*9,axis:new T.Vector3(spread(),spread(),spread()).normalize(),
          color:new T.Color(pane?0x9fb4b8:rng()<.5?0x8b9196:0x474b50)})
      }
    }
    // Wheels and bogies plough through the ballast until the cars stop.
    for(let car=0;car<count;car++){
      if(!wreck.loose[car])continue
      const from=wreck.impacts.find(k=>k.car===car&&k.kind==='derail')?.at??0
      for(let t=from;t<wreck.duration-.5;t+=.13){
        const v=speed(car,t),fast=Math.sqrt(v.x*v.x+v.z*v.z)
        if(fast<1.6)break
        const p=at(car,t,(rng()>.5?1:-1)*.8,.05,(rng()>.5?1:-1)*length*.36)
        if(rng()<.62)burst(t,p,v,.15,Math.round(1+fast*.16),p.y-.15)
        if(rng()<.85)cloud(t,p,v,.75+fast*.045,.05)
      }
    }
    this.sparks.sort((a,b)=>a.at-b.at)
    if(this.sparks.length>2400)this.sparks=this.sparks.filter((_,i,all)=>i%Math.ceil(all.length/2400)===0)
    const end=wreck.duration
    if(wreck.strength>.45){
      if(wreck.broken>=0)this.vents.push(at(wreck.broken,end,0,1.6,0))
      this.vents.push(at(Math.min(count-1,wreck.impacts[0]?.car??0),end,.4,1,-length*.36))
    }
    const mesh=(shape:T.BufferGeometry,key:string,room:number,order:number)=>{
      const out=new T.InstancedMesh(shape,kit.material(key),room)
      out.count=0;out.frustumCulled=false;out.renderOrder=order
      out.setColorAt(0,color.setHex(0xffffff))
      this.group.add(out)
      return out
    }
    this.piece=mesh(new T.BoxGeometry(),'steel',pieceRoom,0)
    this.piece.castShadow=this.piece.receiveShadow=true
    this.spark=mesh(new T.BoxGeometry(1,1,1),'wreck-spark',sparkRoom,0)
    const plane=new T.PlaneGeometry()
    this.dust=Array.from({length:bands},(_,i)=>mesh(plane,'wreck-dust-'+i,puffRoom,7))
  }
  /** `t` runs on after the train has stopped. `glow`: brightness of the day. */
  update(t:number,eye:T.Vector3,glow:number){
    let n=0
    for(const s of this.sparks){
      const age=t-s.at
      if(age<0)break
      if(age>s.life||n>=sparkRoom)continue
      const left=1-age/s.life
      let y=s.y+s.vy*age-gravity*.5*age*age
      const vy=s.vy-gravity*age
      if(y<s.floor)y=s.floor+.02
      dummy.position.set(s.x+s.vx*age,y,s.z+s.vz*age)
      spot.set(s.vx,y>s.floor+.03?vy:.1,s.vz)
      const v=spot.length()||1
      dummy.quaternion.setFromUnitVectors(forward,spot.divideScalar(v))
      dummy.scale.set(.018+.014*left,.018+.014*left,.05+v*.026*left)
      dummy.updateMatrix()
      this.spark.setMatrixAt(n,dummy.matrix)
      this.spark.setColorAt(n++,color.setRGB(.25+.75*left,(.12+.88*left)*left,left*left*left))
    }
    this.show(this.spark,n)
    const counts=this.dust.map(()=>0)
    const puff=(p:Puff,age:number)=>{
      const u=age/p.life,alpha=smoothstep(0,.07,u)*(1-smoothstep(.25,1,u))
      const band=Math.min(bands-1,Math.floor(alpha*bands))
      if(alpha<.05||counts[band]>=puffRoom)return
      const drift=1-Math.exp(-age*1.7)
      dummy.position.set(p.x+p.vx*drift,p.y+p.rise*age,p.z+p.vz*drift)
      spot.copy(eye).sub(dummy.position)
      const far=spot.length()||1
      // Never a sheet right in front of the lens.
      if(far<1.2)return
      dummy.quaternion.setFromUnitVectors(forward,spot.divideScalar(far))
      dummy.rotateZ(p.spin+age*.12)
      const size=mix(p.from,p.to,1-(1-u)*(1-u))
      dummy.scale.set(size,size,1)
      dummy.updateMatrix()
      const mesh=this.dust[band],shade=glow*(1-p.dark)
      mesh.setMatrixAt(counts[band],dummy.matrix)
      mesh.setColorAt(counts[band]++,color.setRGB(shade*.74,shade*.69,shade*.62))
    }
    for(const p of this.puffs){
      const age=t-p.at
      if(age>0&&age<p.life)puff(p,age)
    }
    for(let i=0;i<this.vents.length;i++){
      const v=this.vents[i],from=1.5+i*.4,every=.55
      for(let k=Math.max(0,Math.ceil((t-7-from)/every));from+k*every<t;k++){
        const r=random(k*193+i*17),at=from+k*every
        // The wreck is still moving in the first seconds.
        if(at<3)continue
        puff({at,life:7,x:v.x+r()*.6,y:v.y,z:v.z+r()*.6,vx:1.5+r(),vz:.7*r(),rise:.95+.3*r(),from:.45,to:4.2+1.6*r(),spin:r()*6.3,dark:.68},t-at)
      }
    }
    this.dust.forEach((mesh,i)=>this.show(mesh,counts[i]))
    n=0
    for(const p of this.pieces){
      const age=t-p.at
      if(age<0)continue
      // Time in the air until it lies flat on the ground.
      const fall=(p.vy+Math.sqrt(p.vy*p.vy+2*gravity*Math.max(0,p.y-p.floor)))/gravity,air=Math.min(age,fall)
      const slide=age>fall?.35*(1-Math.exp(-(age-fall)*3)):0
      dummy.position.set(p.x+p.vx*(air+slide),age>fall?p.floor:p.y+p.vy*air-gravity*.5*air*air,p.z+p.vz*(air+slide))
      dummy.quaternion.setFromAxisAngle(p.axis,p.turn*air)
      if(age>fall)dummy.rotation.set(0,p.turn*fall,0)
      dummy.scale.set(p.w,p.h,p.l)
      dummy.updateMatrix()
      this.piece.setMatrixAt(n,dummy.matrix)
      this.piece.setColorAt(n++,p.color)
    }
    this.show(this.piece,n)
  }
  private show(mesh:T.InstancedMesh,n:number){
    mesh.count=n;mesh.visible=n>0
    if(!n)return
    mesh.instanceMatrix.needsUpdate=true
    mesh.instanceColor!.needsUpdate=true
  }
  dispose(){
    this.group.removeFromParent()
    for(const mesh of [this.piece,this.spark,...this.dust]){mesh.geometry.dispose();mesh.dispose()}
  }
}
