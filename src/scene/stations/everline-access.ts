import {Batch,PI,type ProfilePoint} from '../geometry.ts'
import type {Shade} from '../geometry.ts'
import {vergeLand} from '../verge.ts'
import {street} from './forecourt.ts'

// Street stairs, covered bridges, lift towers and name pylons outside the
// EverLine halls. Shapes and colours follow photographs of each exit.
// Positions follow the entrance nodes, steps and footbridges of
// OpenStreetMap where they are mapped. Widths and heights are estimated.
const frame=0xaaa9a3,roof=0x8e897f,tan=0xc4b495,rail=0xb9bcba,pane=0x9fc4c0

export type Access={
  /** Centre of the bridge along the line, from the station centre towards Everland. */
  at:number
  /** 1 is the side of the second track for a train bound for Everland. */
  side:1|-1
  /** Length of the bridge from the wall to the middle of the stairs. */
  reach:number
  /** Direction of the way down along the line. 1 faces Everland. */
  run:1|-1
  /** Lift tower at the end of the bridge. */
  lift?:boolean
  /** Second flight down the opposite way. */
  twin?:boolean
  /** Half the length of the deck along the line. */
  deck?:number
}

// Offsets come from the map. Reach is the distance to the mapped stairs.
// Gojin leaves by the end tower and Giheung through the Bundang Line passage.
export const accesses:Record<string,Access[]>={
  Y111:[{at:-4.6,side:1,reach:4.2,run:-1,twin:true,lift:true,deck:7.7},{at:8,side:-1,reach:4.2,run:1,deck:8}],
  Y112:[{at:-6,side:1,reach:7.4,run:1,lift:true},{at:-5.3,side:-1,reach:20,run:-1,twin:true}],
  Y113:[{at:-3.4,side:1,reach:11.6,run:1,lift:true},{at:-4,side:-1,reach:3.2,run:-1},{at:12,side:-1,reach:3.2,run:1}],
  Y114:[{at:-6,side:1,reach:3.4,run:1,twin:true,lift:true},{at:0,side:-1,reach:3.2,run:1}],
  Y115:[{at:6,side:-1,reach:3.2,run:1}],
  Y116:[{at:-10,side:1,reach:17,run:-1,lift:true},{at:13,side:-1,reach:11,run:1}],
  Y117:[{at:-12,side:-1,reach:3.4,run:-1,lift:true}],
  Y118:[{at:-3,side:1,reach:4.4,run:-1,lift:true},{at:19,side:1,reach:4.4,run:1}],
  Y119:[{at:-13,side:1,reach:4.2,run:-1},{at:18,side:1,reach:4.2,run:1,lift:true}],
  Y120:[{at:-8,side:1,reach:5.6,run:-1,lift:true},{at:7,side:1,reach:6.6,run:1},{at:-17,side:-1,reach:4.2,run:-1}],
  Y122:[{at:-6,side:-1,reach:3.2,run:-1,lift:true}],
  Y123:[{at:-19,side:-1,reach:3.2,run:-1,lift:true},{at:4,side:-1,reach:3.2,run:1}],
  Y124:[{at:0,side:1,reach:4.4,run:-1,twin:true,lift:true},{at:6.4,side:-1,reach:75,run:-1,lift:true}]
}

/** Flight along the line from (d,y) down to the pavement. Returns its foot. */
export function coveredStairs(b:Batch,d:number,x:number,y:number,run:number,width=2.7,canopy:Shade=tan){
  const pitch=.17/.3,guess=street(b,d+run*(y+9)/pitch,x),drop=y-guess
  if(drop<.6)return d
  const n=Math.ceil(drop/.17),rise=drop/n,split=n>16?Math.ceil(n/2):n,land=split<n?1.5:0
  const at=(i:number)=>d+run*(i*.3+(i>split?land:0))
  for(let i=1;i<=n;i++)b.box('granite',at(i-.5),x,y-i*rise+rise/2-.09,width-.24,.18,.3,0x8f8d88)
  if(land)b.box('granite',at(split)+run*land/2,x,y-split*rise-.12,width-.24,.24,land,0x9c9a94)
  // Straight pieces of the slope: upper flight, landing, lower flight.
  const end=at(n),parts:[number,number,number,number][]=[[d,y,at(split),y-split*rise]]
  if(land)parts.push([at(split),y-split*rise,at(split)+run*land,y-split*rise],[at(split)+run*land,y-split*rise,end,guess])
  const slope=(key:string,points:ProfilePoint[],color:Shade)=>{
    for(const [u,p,v,q] of parts){
      const a=Math.min(u,v),z=Math.max(u,v)
      b.sweep(key,a,z,points,color,1.4,30,undefined,undefined,false,undefined,0,(e,_x,h)=>h+p+(q-p)*(e-u)/(v-u))
    }
  }
  const half=width/2
  for(const s of [-1,1]){
    const q=x+s*half
    slope('base',[[q,-.42],[q,.16],[q-s*.13,.16],[q-s*.13,-.42]],0xaaa69c)
    slope('steel',[[q-s*.06,1.02],[q-s*.06,1.09],[q-s*.12,1.09]],rail)
    slope('steel',[[q-s*.06,.6],[q-s*.06,.65]],rail)
    slope('paint',[[q+s*.22,2.42],[q+s*.22,2.72],[q+s*.02,2.72]],frame)
    slope('base',[[q+s*.22,2.72],[x+s*.42,2.86]],canopy)
    for(const k of [.3,.62])slope('base',[[q+s*(.22-k*half),2.77+k*.09],[q+s*(.18-k*half),2.84+k*.09],[q+s*(.14-k*half),2.77+k*.09]],canopy)
  }
  slope('glass',[[x-.42,2.86],[x+.42,2.86]],0xc3dbe0)
  slope('base',[[x-half-.2,2.42],[x+half+.2,2.42]],0x8c877e)
  // Flat canopy over the first steps from the street.
  const lip=guess+2.62
  b.box('base',end+run*.75,x,lip+.17,width+.62,.42,1.9,0x9a958b)
  for(const s of [-1,1])b.pole('paint',end+run*1.35,x+s*(half+.06),guess+1.3,.06,2.62,frame)
  for(const [u,p,v,q] of parts){
    const m=Math.max(1,Math.round(Math.abs(v-u)/2.3))
    for(let i=0;i<m;i++){
      const t=(i+.5)/m,e=u+(v-u)*t,h=p+(q-p)*t
      for(const s of [-1,1])b.box('paint',e,x+s*(half-.02),h+1.25,.08,2.6,.08,frame)
      if(t>0)for(const s of [-1,1])for(const g of [-.25,.25])b.box('steel',e+(v-u)*g/m,x+s*(half-.06),h+(q-p)*g/m+.58,.035,.9,.035,rail)
    }
  }
  // Column pair beneath the landing or the top of the flight.
  const site=land?at(split)+run*land/2:d+run*.6,top=land?y-split*rise-.24:y-.5,foot=street(b,site,x)
  if(top-foot>1)b.box('cement',site,x,(top+foot)/2-.2,1.1,top-foot+.4,.6,0xb3afa6)
  b.box('granite',end+run*.65,x,guess-.14,width+.5,.32,1.6,0xaaa8a1)
  b.box('bumps',end+run*1.2,x,guess+.032,width-.4,.02,.45)
  return end+run*1.6
}

/** Glass lift tower from the street to the deck at height y. */
export function liftTower(b:Batch,d:number,x:number,y:number,tone:Shade,s:number){
  const foot=street(b,d,x),top=y+3.7,h=top-foot,l=1.16
  for(const u of [-1,1])for(const v of [-1,1])b.box('paint',d+u*l,x+v*l,(top+foot)/2-.15,.22,h+.3,.22,frame)
  const levels=[foot+2.45,...(y-foot>5?[(foot+y+2.45)/2]:[]),y,y+2.5,top]
  for(const q of levels)for(const u of [-1,1]){
    b.box('paint',d+u*l,x,q,2*l,.2,.2,frame);b.box('paint',d,x+u*l,q,.2,.2,2*l,frame)
  }
  for(const u of [-1,1]){
    b.box('glass',d+u*l,x,(top+foot)/2,2*l-.2,h-.2,.03,pane)
    b.box('glass',d,x+u*l,(top+foot)/2,.03,h-.2,2*l-.2,pane)
    // Printed band in the station colour above the street doors.
    b.box('paint',d+u*(l+.025),x,foot+2.75,2*l-.2,.4,.02,tone)
    b.box('paint',d,x+u*(l+.025),foot+2.75,.02,.4,2*l-.2,tone)
  }
  b.box('steel',d,x+s*(l+.03),foot+1.08,.05,2.16,1.1,0x8b9190)
  b.box('rubber',d,x+s*(l+.06),foot+1.08,.02,2.1,.03,0x33383a)
  b.box('steel',d,x,(foot+top)/2,.9,h-1,.1,0x7d8485)
  b.box('base',d,x,top+.14,2*l+.5,.16,2*l+.5,roof)
  b.box('granite',d,x,foot-.1,2*l+.5,.32,2*l+.5,0xaaa8a1)
}

/** Upright name board in the station colour on a dark post. */
export function namePylon(b:Batch,key:string|undefined,d:number,x:number,tone:Shade){
  const y=street(b,d,x)
  b.box('paint',d,x,y+.75,.3,1.9,.16,0x3f4241)
  b.box('paint',d,x,y+3.95,.72,4.7,.2,tone)
  for(const o of [-1,1])if(key)b.face(key,d+o*.106,x,y+3.95,.7,4.67,o>0?PI:0)
}

/** Covered bridge out of the hall with stairs, lift and pylon at its end. */
export function access(b:Batch,centre:number,wall:number,y:number,o:Access,dir:number,key:string|undefined,tone:Shade){
  const s=o.side*dir,run=o.run*dir,at=centre+dir*o.at,end=wall+s*o.reach,far=end+s*1.55,half=1.7,deck=o.deck??half
  // Dark doorway in the cladding, the deck and its shallow roof.
  b.box('rubber',at,wall+s*.03,y+1.3,.05,2.6,2*half-.3,0x394346)
  b.box('glass',at,wall+s*.08,y+1.3,.02,2.5,2*half-.5,pane)
  const slab=(p:number,q:number,long:number)=>{
    const m=(p+q)/2,w=Math.abs(q-p)
    b.box('base',at,m,y-.3,w,.56,2*long,0xb0aca2)
    b.box('granite',at,m,y-.012,w-.05,.03,2*long-.1,0x9d9a94)
    b.box('base',at,m,y+2.86,w+.1,.14,2*long+.5,roof)
    b.box('base',at,m,y+2.98,w,.12,1.6,roof)
  }
  const post=(d:number,x:number)=>b.box('paint',d,x,y+1.4,.1,2.84,.1,frame)
  // Barrier along the bridge (along=0) or along the line.
  const barrier=(d:number,x:number,w:number,l:number)=>{
    b.box('glass',d,x,y+.58,Math.max(.03,w),.8,Math.max(.03,l),0x8fb0a9)
    for(const h of [.12,1.1])b.box('steel',d,x,y+h,Math.max(.06,w),.06,Math.max(.06,l),rail)
  }
  const inner=end-s*1.55,long=s*(inner-wall)
  slab(inner,far,deck)
  if(long>.3){
    slab(wall,inner,half)
    const n=Math.max(1,Math.round(long/2.6))
    for(const k of [-1,1]){
      barrier(at+k*(half-.06),(wall+inner)/2,long,0)
      for(let i=0;i<=n;i++)post(at+k*(half-.06),wall+s*(.1+(long-.1)*i/n))
    }
  }
  const across=Math.max(1,Math.round(2*deck/2.6))
  for(let i=0;i<=across;i++)post(at-deck+.06+(2*deck-.12)*i/across,far-s*.06)
  barrier(at,far-s*.06,0,2*deck-.1)
  if(deck>half)for(const k of [-1,1])barrier(at+k*(deck+half)/2,inner+s*.06,0,deck-half)
  if(!o.twin&&!o.lift)barrier(at-run*(deck-.06),end,2.7,0)
  // Columns under the end of the bridge and at intervals below a long one.
  const land=vergeLand.get(b.course),under=y-.58
  const support=(x:number)=>{
    const foot=street(b,at,x),p=b.coord(at,x,0)
    if(under-foot<1||land?.railPierClear&&!land.railPierClear(p.x,p.z,.9))return
    b.box('cement',at,x,(under+foot)/2-.2,1.2,under-foot+.4,1.2,0xb3afa6)
  }
  support(end)
  for(let q=o.reach-18;q>5;q-=18)support(wall+s*q)
  const bottom=coveredStairs(b,at+run*deck,end,y,run)
  if(o.twin)coveredStairs(b,at-run*deck,end,y,-run)
  if(o.lift){
    if(o.twin)liftTower(b,at,far+s*1.3,y,tone,s)
    else liftTower(b,at-run*(deck+1.28),end,y,tone,s)
  }
  namePylon(b,key,bottom+run*.4,end+s*2.3,tone)
}

/** Wide granite steps from the plaza to a ground-level hall, as at Chodang. */
export function plazaSteps(b:Batch,d:number,wall:number,y:number,s:number){
  const guess=street(b,d,wall+s*7),n=Math.max(1,Math.round((y-guess)/.16)),rise=(y-guess)/n
  if(y-guess<.4||n>24)return
  for(let i=0;i<n;i++){
    const out=2.6+(n-1-i)*.36
    b.box('granite',d,wall+s*out/2,guess+(i+.5)*rise-.05,out,rise+.1,8.4+(n-1-i)*.72,i%2?0xb9b6ae:0xc3c0b8)
  }
  b.box('rubber',d,wall+s*.03,y+1.4,.05,2.8,6.4,0x394346)
  b.box('glass',d,wall+s*.08,y+1.4,.02,2.7,6.2,pane)
  for(let i=0;i<=4;i++)b.box('paint',d-3.2+i*1.6,wall+s*.1,y+1.4,.08,2.8,.09,frame)
  // Shallow arched canopy on two posts.
  for(let i=0;i<6;i++){
    const u=-3.9+i*1.3,h=(q:number)=>y+2.95+.75*(1-(q/3.9)**2)
    b.quad('base',b.coord(d+u,wall,h(u)),b.coord(d+u+1.3,wall,h(u+1.3)),b.coord(d+u+1.3,wall+s*2.8,h(u+1.3)),b.coord(d+u,wall+s*2.8,h(u)),0xb5b1a8)
  }
  for(const k of [-1,1])b.pole('paint',d+k*3.6,wall+s*2.5,y+1.5,.07,3,frame)
}

/** Open steel stairs and a glass lift shaft outside the end of a raised hall,
 * between the platform and the ticket hall. Photographs of Jiseok,
 * Gimnyangjang, Gojin, Bopyeong and Dunjeon show them beside the viaduct.
 * out points away from the hall and s from the wall towards the track. */
export function endStairs(b:Batch,end:number,wall:number,out:number,s:number,f:number,low:number,eave:number,ground?:number){
  const x=wall+s*1.4,d=end+out*1.75,base=ground??low,l=1.08
  for(const u of [-1,1])for(const v of [-1,1])b.box('paint',d+u*l,x+v*l,(eave+base)/2,.2,eave-base,.2,frame)
  for(const y of [low,(low+f)/2,f,f+2.7,eave,...(ground===undefined?[]:[(low+base)/2])])for(const u of [-1,1]){
    b.box('paint',d+u*l,x,y,2*l,.18,.18,frame);b.box('paint',d,x+u*l,y,.18,.18,2*l,frame)
  }
  for(const u of [-1,1]){
    b.box('glass',d+u*l,x,(eave+base)/2,2*l-.2,eave-base,.03,pane)
    b.box('glass',d,x+u*l,(eave+base)/2,.03,eave-base,2*l-.2,pane)
  }
  b.box('base',d,x,eave+.12,2*l+.4,.14,2*l+.4,roof)
  // Flights turn back on themselves beside each other.
  const near=end+out*3.3,run=3.3,n=4,h=(f-low)/n
  const at=(t:number)=>near+out*(1+t*run)
  for(let i=0;i<n;i++){
    const down=i%2===0,lane=x+(i%2?-.62:.62),y=f-i*h,to=y-h
    for(let k=0;k<8;k++){
      const t=(k+.5)/8
      b.box('steel',at(down?t:1-t),lane,y-h*(k+1)/8+.02,1.04,.045,.34,0xb4b6b3)
    }
    for(const o of [-.55,.55]){
      const p=(t:number,q:number)=>b.coord(at(down?t:1-t),lane+o,q)
      b.rod('paint',p(0,y-.12),p(1,to-.12),.1,frame,.05)
      b.rod('steel',p(0,y+.98),p(1,to+.98),.025,rail)
      b.rod('steel',p(0,y+.52),p(1,to+.52),.018,rail)
    }
    const landing=down?near+out*(1+run+.5):near+out*.5
    b.box('paint',landing,x,to-.09,2.4,.18,1.05,frame)
    b.box('steel',landing+(down?1:-1)*out*.5,x,to+1,2.4,.05,.05,rail)
  }
  b.box('paint',near+out*.5,x,f-.09,2.4,.18,1.05,frame)
  b.box('cement',(near+out*(run+2)+end)/2,x,low-.2,2.7,.4,run+5.3,0xa9a59b)
  for(const o of [-1.25,1.25])for(const q of [near+out*.05,near+out*(run+1.98)])b.box('paint',q,x+o,(f+1+low)/2,.12,f+1-low,.12,frame)
}

// Footbridges with bends, from OpenStreetMap: distance along the line towards
// Everland, and out from the line on the side of the second track. The first
// distance out is from the wall instead. The last leg comes down to the street.
// Bopyeong: way 408516807, across the Gyeongan stream to exit 1.
// Jiseok: way 1307357196, the ramp from the lift to exit 1.
export const footbridges:Record<string,[number,number][]>={
  Y112:[[-6.2,8.9],[-55.4,37.1]],
  Y122:[[3.2,0],[.9,49.1],[2.6,81.8],[6.8,93.2],[34.3,123.5]]
}
export function footbridge(b:Batch,centre:number,axis:number,wall:number,y:number,route:[number,number][],dir:number,key:string|undefined,tone:Shade){
  const half=1.6,plan=route.map(([t,q],i):[number,number]=>[centre+dir*t,(i?axis:wall)+dir*q])
  const last=plan.length-1,ground=street(b,...plan[last])+.12
  const level=(i:number)=>i===last?Math.min(y,ground):y
  const land=vergeLand.get(b.course)
  for(let i=0;i<last;i++){
    const [p,q]=[plan[i],plan[i+1]],l=Math.hypot(q[0]-p[0],q[1]-p[1]),u=[(q[0]-p[0])/l,(q[1]-p[1])/l]
    const at=(t:number,o:number,h:number)=>b.coord(p[0]+u[0]*t-u[1]*o,p[1]+u[1]*t+u[0]*o,level(i)+(level(i+1)-level(i))*t/l+h)
    // Both windings, because the plan is mirrored for trains to Giheung.
    const plate=(mat:string,c:Parameters<typeof at>[],paint:number)=>{
      const [e,f,g,h]=c.map(v=>at(...v))
      b.quad(mat,e,f,g,h,paint);b.quad(mat,h,g,f,e,paint)
    }
    plate('granite',[[0,-half,0],[l,-half,0],[l,half,0],[0,half,0]],0xa8a49b)
    plate('cement',[[0,-half,-.62],[l,-half,-.62],[l,half,-.62],[0,half,-.62]],0x96938b)
    const n=Math.max(1,Math.round(l/2.4))
    for(const o of [-half,half]){
      plate('base',[[0,o,-.62],[l,o,-.62],[l,o,.06],[0,o,.06]],0xb5b1a7)
      for(const h of [.14,.62,1.16])b.rod('steel',at(0,o,h),at(l,o,h),.028,rail)
      for(let k=0;k<=n;k++)b.rod('steel',at(l*k/n,o,0),at(l*k/n,o,1.16),.032,rail)
    }
    for(let t=i?l:Math.min(l,30);t<=l+.1&&(i<last-1||last===1&&t<l-9);t+=30){
      const d=p[0]+u[0]*Math.min(t,l),x=p[1]+u[1]*Math.min(t,l),foot=street(b,d,x),c=b.coord(d,x,0)
      const top=level(i)+(level(i+1)-level(i))*Math.min(t,l)/l
      if(top-foot<1.4||land?.railPierClear&&!land.railPierClear(c.x,c.z,1))continue
      b.pole('cement',d,x,(top-.7+foot)/2-.6,.62,top-.7-foot+1.2,0xaaa69c)
      b.box('cement',d,x,top-.86,3.1,.5,1.3,0xaaa69c)
    }
  }
  namePylon(b,key,plan[last][0],plan[last][1]+dir*2.6,tone)
}
