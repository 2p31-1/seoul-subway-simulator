import * as T from 'three'
import type {Course} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {tint} from '../geometry.ts'
import {bankSurface,railFoot} from '../rail-ground.ts'
import {gapAt} from '../way.ts'
import {vaultPoint} from '../mountain-tunnel.ts'

// 부발역 앞 주황색 아치교와 삼동역 앞 굴 오른쪽의 검은 옹벽. 다리의 앞뒤 끝은
// OpenStreetMap 길 584256465와 589046362에서 읽었다. 아치의 자리와 폭, 높이는
// 운전실 영상 y1SC3C0GhiI 2262–2271초에서, 옹벽은 552–558초에서 어림했다.
const spring=3738,span=72,rise=13.4,sunk=1.2
const foot=4.05,top=1.45,wide=.62,deep=.85,parts=14
const orange=0xd8693c

type Site={a:number,z:number}
function site(c:Course,code:string,from:number,to:number):Site|undefined{
  if(c.line.code!=='Kh')return
  const st=c.stations.find(s=>s.stop.code===code)
  if(!st)return
  const p=st.d+c.dir*from,q=st.d+c.dir*to
  return {a:Math.min(p,q),z:Math.max(p,q)}
}
export const archSite=(c:Course)=>site(c,'K417',spring,spring+span)
export const cutSite=(c:Course)=>site(c,'K412',199,245)

/** Height above rail and sideways offset from the outer track of the rib centre. */
export function ribAt(t:number):[y:number,out:number]{
  const k=4*t*(1-t)
  return [k*(rise+sunk)-sunk,foot-(foot-top)*k]
}

/** Two box ribs leaning towards each other, tied by three beams at the crown. */
export function orangeArch(b:Batch,a:number,z:number){
  const c=b.course,s=archSite(c)
  if(!s||s.a<a||s.a>=z)return
  const at=(t:number,side:number,along:number,across:number,up:number)=>{
    const d=s.a+span*t+along,[y,out]=ribAt(t)
    return b.coord(d,(side<0?0:gapAt(c,d))+side*(out+across),y+up)
  }
  for(const side of [-1,1]){
    // Corners run round the box: outer foot, inner foot, inner head, outer head.
    const ring=(t:number)=>{
      const slope=4*(1-2*t)*(rise+sunk)/span,n=Math.hypot(1,slope)
      const l=-slope/n*deep,h=deep/n
      return [[wide,-1],[-wide,-1],[-wide,1],[wide,1]].map(([x,e])=>at(t,side,l*e,x,h*e))
    }
    const shade=[tint(orange,.55),tint(orange,.8),orange,tint(orange,.92)]
    for(let i=0;i<parts;i++){
      const p=ring(i/parts),q=ring((i+1)/parts)
      for(let j=0;j<4;j++){
        const k=(j+1)%4
        const face:[T.Vector3,T.Vector3,T.Vector3,T.Vector3]=[p[j],p[k],q[k],q[j]]
        if(side*c.layoutSign(s.a)<0)face.reverse()
        b.quad('paint',...face,shade[j])
      }
    }
    for(let i=2;i<=7;i++){
      const t=i/9,[y]=ribAt(t),d=s.a+span*t,x=(side<0?0:gapAt(c,d))+side*3.75
      if(y>4)b.rod('steel',at(t,side,0,wide*.6,-deep*.8),b.coord(d,x,.9),.045,0xc9ccca)
    }
  }
  for(const t of [.36,.5,.64]){
    const d=s.a+span*t,g=gapAt(c,d),[y,out]=ribAt(t),w=g+2*out-2*wide+.1
    b.box('paint',d,g/2,y+.05,w,.9,1.1,tint(orange,.9))
    // Haunches where the beam meets the ribs.
    for(const side of [-1,1])
      b.box('paint',d,g/2+side*(w/2-.55),y-.55,1.7,.5,1,tint(orange,.8),0,0,side*.72)
  }
}

/** Dark sprayed face held back by the hill to the right of the first tunnel. */
export function darkCut(b:Batch,a:number,z:number){
  const c=b.course,s=cutSite(c)
  if(!s)return
  const u=Math.max(a,s.a),v=Math.min(z,s.z)
  if(v-u<.05)return
  const side=c.dir
  const height=(d:number)=>{
    const t=c.dir>0?(d-s.a)/(s.z-s.a):(s.z-d)/(s.z-s.a)
    return 1.6+4.6*Math.min(1,t*1.5)
  }
  const at=(d:number,y:number,back:number)=>
    b.coord(d,(side<0?0:gapAt(c,d))+side*(4.3+y*.16+back),y)
  const n=Math.max(1,Math.ceil((v-u)/4))
  for(let i=0;i<n;i++){
    const p=u+(v-u)*i/n,q=u+(v-u)*(i+1)/n
    const face=(y0:(d:number)=>number,y1:(d:number)=>number,b0:number,b1:number,color:number,key='cement')=>{
      const four:[T.Vector3,T.Vector3,T.Vector3,T.Vector3]=
        [at(p,y0(p),b0),at(q,y0(q),b0),at(q,y1(q),b1),at(p,y1(p),b1)]
      if(side*c.layoutSign(p)<0)four.reverse()
      b.quad(key,...four,color,key==='cement'?2.5:23)
    }
    face(()=>-.6,height,0,0,0x5a5e61)
    face(height,d=>height(d)+.05,0,.5,0xa39d8f)
    face(d=>height(d)+.05,()=>-1.5,.5,15,0xffffff,bankSurface(b))
  }
}

/** Two lift towers with a blue-roofed passage and stair on the left of the
 * bank past Samdong (y1SC3C0GhiI 537-552 s). The first tower stands where the
 * clear screen begins. Sizes and the run of the stair are estimated from the
 * angle of view, and the far tower from the time the train takes to reach it. */
export const liftSite=(c:Course)=>site(c,'K412',117.4,120)
const FAR_LIFT=38
export function hillLift(b:Batch,a:number,z:number){
  const c=b.course,s=liftSite(c)
  if(!s||s.a<a||s.a>=z)return
  const side=-c.dir,d=(s.a+s.z)/2,x=(q:number,out:number)=>(side<0?0:gapAt(c,q))+side*out
  const frame=0xa9b2b4,blue=0x31578c,rib=0x7d9cc9
  const tower=(q:number)=>{
    const low=Math.min(-3.6,railFoot(c,q,x(q,8),-6,3,3))-.6,top=3.5,mid=(low+top)/2,tall=top-low
    b.box('glass',q,x(q,7.4),mid,2.3,tall-.4,2.3,0x5f8f8a)
    for(const o of [-1,1])for(const e of [-1,1])b.box('paint',q+o*1.2,x(q,7.4+e*1.2),mid,.2,tall,.2,frame)
    for(let y=top-.1;y>low;y-=1.55)for(const o of [-1,1]){
      b.box('paint',q+o*1.2,x(q,7.4),y,2.4,.14,.14,frame);b.box('paint',q,x(q,7.4+o*1.2),y,.14,.14,2.4,frame)
    }
    b.box('base',q,x(q,7.4),top+.1,2.9,.24,2.9,0xd5d9d9)
  }
  tower(d);tower(d+c.dir*FAR_LIFT)
  // One bay of deck, rails and arched blue sheet between two cross sections.
  type At=(q:number,y:number)=>T.Vector3
  const arch=[[-1.5,2.2],[-.95,2.62],[0,2.8],[.95,2.62],[1.5,2.2]]
  const bay=(p:At,n:At)=>{
    b.quad('cement',p(-1.2,0),n(-1.2,0),n(1.2,0),p(1.2,0),0xb7b9b4,2)
    for(const q of [-1.2,1.2]){
      b.quad('cement',p(q,-.45),n(q,-.45),n(q,0),p(q,0),0xa5a9a7,2)
      for(const y of [.45,.75,1.05])b.rod('steel',p(q,y),n(q,y),.03,0xc6cccd)
      b.rod('paint',p(q,-.2),p(q,2.4),.055,rib)
    }
    for(let i=0;i<4;i++){
      const [q,y]=arch[i],[r,w]=arch[i+1]
      b.quad('paint',p(q,y),n(q,y),n(r,w),p(r,w),blue)
      b.rod('paint',p(q,y+.02),p(r,w+.02),.045,rib)
    }
  }
  // The stair leaves the tower towards the station and drifts away from the bank.
  const run=27,n=9,end=Math.min(-3.6,railFoot(c,d-c.dir*run,x(d-c.dir*run,13),-6,3,3)+.2)
  const stair=(i:number):At=>(q,y)=>{
    const t=i/n,e=d-c.dir*(1.3+run*t)
    return b.coord(e,x(e,9+4.4*t+q),-1.6+(end+1.6)*t+y)
  }
  for(let i=0;i<n;i++)bay(stair(i),stair(i+1))
  // The level passage runs on between the towers, its roof just under the eye.
  const m=12,level=(i:number):At=>(q,y)=>{
    const e=d+c.dir*(1.3+(FAR_LIFT-2.6)*i/m)
    return b.coord(e,x(e,7.6+q),-2.3+y)
  }
  for(let i=0;i<m;i++)bay(level(i),level(i+1))
}

/** Mouth of the first bore past Samdong, on the course's own chainage. */
export function headwallSite(c:Course){
  const s=site(c,'K412',200,300)
  if(!s)return
  const zone=c.track.zones.find(([d])=>d>s.a&&d<s.z)
  return zone&&{d:zone[0],into:zone[1]?1:-1}
}

/** Flat stained headwall with a railing on top, in front of the vault ring. */
export function flatHeadwall(b:Batch,a:number,z:number){
  const c=b.course,s=headwallSite(c)
  if(!s||s.d<a||s.d>=z)return
  const {into}=s,mid=gapAt(c,s.d)/2,half=mid+3.45+4,crown=9.7,pale=0xc6cccf
  const n=20,out=.85
  const rim=(i:number):[number,number]=>{
    const {x,y}=vaultPoint(2*mid,i*28/n)
    return [x,y]
  }
  const at=(x:number,y:number,t=-out)=>b.coord(s.d+into*t,x,y)
  const face=(...p:T.Vector3[])=>{
    if(into*c.layoutSign(s.d)<0)p.reverse()
    b.quad('cement',p[0],p[1],p[2],p[3],pale,2.5)
  }
  for(let i=0;i<n;i++){
    const [x,y]=rim(i),[u,v]=rim(i+1)
    face(at(x,y),at(u,v),at(u,crown),at(x,crown))
    // Soffit back to the lining.
    b.quad('cement',...(into*c.layoutSign(s.d)<0?[at(u,v),at(x,y),at(x,y,.1),at(u,v,.1)]:[at(x,y),at(u,v),at(u,v,.1),at(x,y,.1)]) as [T.Vector3,T.Vector3,T.Vector3,T.Vector3],tint(pale,.6),2.5)
  }
  const d=s.d-into*out
  for(const side of [-1,1]){
    const x0=mid+side*(mid+3.45),x1=mid+side*half
    b.box('cement',d+into*.45,(x0+x1)/2,(crown-.6)/2,Math.abs(x1-x0),crown+.6,.9,pale)
  }
  b.box('cement',d+into*.3,mid,crown+.15,2*half+.5,.3,1.2,tint(pale,1.08))
  for(const y of [.75,1.45])b.box('steel',d+into*.3,mid,crown+.3+y,2*half,.05,.05,0xaab3b2)
  for(let i=0;i<=9;i++)b.box('steel',d+into*.3,mid-half+2*half*i/9,crown+1.03,.06,1.46,.06,0xaab3b2)
}

/** Banks without the usual wire fence: the whole Gyeonggang Line
 * (y1SC3C0GhiI) and the Suin Line from Omokcheon to Handaeap (9Ea7jFvnkZQ). */
export const openShoulder=(c:Course,d:number)=>c.line.code==='Kh'||
  c.line.code==='Kd'&&[c.before(d),c.stations[c.before(d).index+1]].every(s=>/^K2(4[7-9]|5[01])$/.test(s?.stop.code??''))
