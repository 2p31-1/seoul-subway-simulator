import {Quaternion,Vector3} from 'three'
import type {Course} from '../course.ts'
import {embankment,type Pose,type Surroundings,type Wreck} from './derailment.ts'
import {clamp,mix,smoothstep} from '../lines.ts'

/** Cameras outside the train during and after a derailment. */
export type WreckMode='exterior'|'side'|'top'|'scene'
export type WreckEye={eye:Vector3;focus:Vector3;up:Vector3;fov:number;distance:number;sky:boolean}

/** `turn` and `tilt` in radians by dragging. `place`: the middle of the
 * emergency services, and `after` the seconds since everything stopped. */
export function wreckEye(mode:WreckMode,c:Course,wreck:Wreck,start:number,side:-1|1,car:number,t:number,after:number,
  turn:number,tilt:number,small:number,around:Surroundings,place?:Vector3,view=0):WreckEye{
  const pose:Pose={position:new Vector3(),rotation:new Quaternion()},count=c.line.train.count
  const {width,height}=c.line.train
  const middle=(i:number,at=t)=>{
    wreck.pose(clamp(i,0,count-1),at,width,pose)
    return new Vector3(0,height*.45,0).applyQuaternion(pose.rotation).add(pose.position)
  }
  const nose=start+c.halfTrain-car*c.lengthOfCar,first=c.frame(nose)
  // Eased over a few moments, or every blow would jolt the lens.
  const focus=new Vector3()
  for(let k=0;k<4;k++)for(const i of [car,car+1])focus.add(middle(i,Math.max(0,t-k*.12)))
  focus.multiplyScalar(1/8)
  // Once a car has broken in two, that is where to look.
  if(wreck.broken>=0&&!wreck.closed)focus.lerp(middle(wreck.broken),(mode==='side'?.5:.85)*smoothstep(wreck.breaks-.2,wreck.breaks+1.6,t))
  const along=(focus.x-first.x)*first.dx+(focus.z-first.z)*first.dz,distance=nose+along
  const up=new Vector3(0,1,0),eye=new Vector3()
  const lift=()=>{
    const land=around.ground(eye.x,eye.z),roof=around.roof(eye.x,eye.z)
    if(Number.isFinite(land))eye.y=Math.max(eye.y,land+1.7)
    if(roof>eye.y-2)eye.y=roof+4
  }
  if(mode==='scene'&&place){
    const p=c.frame(distance),last=middle(Math.min(count-1,car+3))
    // Look across the vehicles at the train, and move slowly round them. The
    // train may be far away, as on a bridge with the vehicles on the bank.
    const gap=Math.hypot(place.x-focus.x,place.z-focus.z),target=place.clone()
    if(!wreck.closed){
      target.lerp(focus.clone().lerp(last,.12),Math.min(.34,15/Math.max(gap,1)))
      // The train may stand high above them.
      target.y=Math.min(target.y,place.y+2)
    }
    const base=wreck.closed?p.yaw:Math.atan2(place.x-focus.x,place.z-focus.z)
    const yaw=base+view-turn+.03*Math.min(after,60)
    const flat=wreck.closed?21:clamp(gap*.2+26,28,40)
    const rise=clamp(.37-tilt*.8,.06,1.3)
    eye.set(target.x+Math.sin(yaw)*flat*Math.cos(rise),target.y+flat*Math.sin(rise)+1,target.z+Math.cos(yaw)*flat*Math.cos(rise))
    lift()
    // The report stands on the right, or at the bottom of an upright phone.
    if(small>.4)target.y-=flat*.3
    else{target.x+=Math.cos(yaw)*flat*.25;target.z-=Math.sin(yaw)*flat*.25}
    return {eye,focus:target,up,fov:52+small*14,distance,sky:true}
  }
  if(wreck.closed){
    // Between the walls: from the roof of the tunnel, or beside the track.
    // The front of the train, now or where it will stop.
    const front=(moment:number)=>{
      wreck.pose(0,moment,width,pose)
      return new Vector3(0,height*.5,-c.lengthOfCar/2).applyQuaternion(pose.rotation).add(pose.position)
    }
    const now=front(t),to=mode==='side'?front(99):now,head=c.frame(start+c.halfTrain)
    // Along the bend of the track, not along the first tangent.
    let at=start+c.halfTrain+(to.x-head.x)*head.dx+(to.z-head.z)*head.dz
    for(let k=0;k<4;k++){const q=c.frame(at);at+=(to.x-q.x)*q.dx+(to.z-q.z)*q.dz}
    at+=(mode==='top'?5.5:mode==='side'?9:7.5)-Math.abs(Math.sin(turn/2))*2.5
    const lateral=mode==='top'?side*.9:mode==='side'?-side*1.5:-side*1.05
    const q=c.place(at,clamp(lateral+Math.sin(turn)*1.2,-1.55,1.55),mode==='top'?4.3:clamp(2.4-tilt*1.6,1,3.9))
    eye.set(q.x,q.y,q.z)
    return {eye,focus:now,up,fov:(mode==='side'?66:78)+small*8,distance:at,sky:false}
  }
  const p=c.frame(distance),face=-side
  if(mode==='top'){
    const yaw=p.yaw-turn,rise=clamp(44-tilt*26,9,90)
    eye.set(focus.x+Math.sin(yaw)*rise*.16,focus.y+rise,focus.z+Math.cos(yaw)*rise*.16)
    lift()
    up.set(-Math.sin(yaw),0,-Math.cos(yaw))
    return {eye,focus:new Vector3(focus.x+p.dx*-9,focus.y,focus.z+p.dz*-9),up,fov:60+small*10,distance,sky:true}
  }
  if(mode==='side'){
    // Stands still beside the line and lets the train come past.
    const end=middle(car,99).add(middle(car+2,99)).multiplyScalar(.5)
    let at=nose
    for(let k=0;k<6;k++){const q=c.frame(at);at+=(end.x-q.x)*q.dx+(end.z-q.z)*q.dz}
    at+=7
    const q=c.place(at,face*21,3.6)
    eye.set(q.x,q.y,q.z);lift()
    const to=new Vector3(focus.x-eye.x,focus.y-eye.y,focus.z-eye.z),far=to.length()
    const yaw=Math.atan2(to.x,to.z)-turn,pitch=clamp(Math.asin(clamp(to.y/far,-1,1))+tilt*.8,-1.3,1.3)
    const aim=new Vector3(eye.x+Math.sin(yaw)*Math.cos(pitch)*far,eye.y+Math.sin(pitch)*far,eye.z+Math.cos(yaw)*Math.cos(pitch)*far)
    return {eye,focus:aim,up,fov:mix(58,34,smoothstep(25,95,far))+small*9,distance:at,sky:true}
  }
  const yaw=p.yaw+Math.PI+side*1.05-turn,rise=clamp(.32-tilt*.8,.04,1.35),far=25
  eye.set(focus.x+Math.sin(yaw)*far*Math.cos(rise),focus.y+far*Math.sin(rise),focus.z+Math.cos(yaw)*far*Math.cos(rise))
  lift()
  return {eye,focus,up,fov:55+small*12,distance,sky:true}
}

/** The angle from which both the vehicles at `spots` and the wreck are in
 * plain sight. */
export function sceneAngle(c:Course,wreck:Wreck,start:number,side:-1|1,car:number,place:Vector3,around:Surroundings,spots:Vector3[]){
  let best=-Infinity,out=.62*side
  const cars=wreck.closed?[]:Array.from({length:c.line.train.count+(wreck.broken<0?0:1)},(_,i)=>wreck.pose(i,99,3,{position:new Vector3(),rotation:new Quaternion()}))
  const ahead=cars.map(p=>new Vector3(0,0,1).applyQuaternion(p.rotation))
  let at=start+c.halfTrain
  for(let k=0;k<6;k++){const q=c.frame(at);at+=(place.x-q.x)*q.dx+(place.z-q.z)*q.dz}
  const line=c.frame(at),bank=wreck.closed?undefined:embankment(c,at)
  const leaves=(x:number,z:number)=>!!around.woods&&[-4,4].some(u=>around.woods!(x+u,z)||around.woods!(x,z+u))
  /** Behind the viaduct or a pier of it, in the bank below the tracks or the
   * bed of others, or behind a car: half its length and width from the middle. */
  const hidden=(x:number,y:number,z:number)=>!wreck.closed&&y<line.y+.4&&Math.abs((x-line.x)*line.dz-(z-line.z)*line.dx)<4.6||!!bank&&y<bank(x,y,z)||!wreck.closed&&y<line.y-.2&&!!around.yard?.(x,z)||cars.some(({position:p},i)=>{
    const a=ahead[i],dx=x-p.x,dz=z-p.z
    return y<p.y+4.2&&Math.abs(dx*a.x+dz*a.z)<c.lengthOfCar/2&&Math.abs(dx*a.z-dz*a.x)<2
  })
  const pose=wreck.pose(wreck.broken>=0?wreck.broken:car,99,3,{position:new Vector3(),rotation:new Quaternion()})
  const near=!wreck.closed&&Math.hypot(place.x-pose.position.x,place.z-pose.position.z)<190
  for(let i=0;i<14;i++){
    const angle=(i%2?-1:1)*(Math.floor(i/2)*.45+.4)*side
    const {eye,focus}=wreckEye('scene',c,wreck,start,side,car,wreck.duration,0,0,0,0,around,place,angle)
    // The rest of the picture counts for less than the way it is seen.
    let score=-Math.abs(angle)*.7-Math.max(0,eye.y-place.y-16)*.08
    // Left of the report in a picture of 16 by 9, by the tangents of its half.
    const fx=focus.x-eye.x,fy=focus.y-eye.y,fz=focus.z-eye.z,flat=Math.sqrt(fx*fx+fz*fz),far=Math.sqrt(flat*flat+fy*fy)
    for(const s of spots){
      const x=s.x-eye.x,y=s.y-eye.y,z=s.z-eye.z,level=(x*fx+z*fz)/flat
      const depth=Math.max(.1,(level*flat+y*fy)/far),right=(z*fx-x*fz)/flat/depth/.867,rise=(y*flat-level*fy)/far/depth/.488
      if(right<-.9||right>.12)score-=1.5
      if(rise<-.88||rise>.8)score-=1.5
    }
    for(const to of near?[...spots,pose.position]:spots)for(let k=1;k<20;k++){
      const x=mix(eye.x,to.x,k/20),y=mix(eye.y,to.y+1,k/20),z=mix(eye.z,to.z,k/20),weight=to===pose.position?.4:.5
      if(around.roof(x,z)>y)score-=1.2*weight
      if(around.ground(x,z)>y)score-=.8*weight
      if(to!==pose.position&&hidden(x,y,z))score-=.6
      if(to!==pose.position&&y<around.ground(x,z)+10&&leaves(x,z))score-=.3
    }
    if(score>best){best=score;out=angle}
  }
  return out
}
