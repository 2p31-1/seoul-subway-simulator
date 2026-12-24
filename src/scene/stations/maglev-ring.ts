import type {Shed} from './arex-parts.ts'
import {bar,ground,mass,panel,pillar,type Spot} from './arex-hall-parts.ts'
import {tint} from '../geometry.ts'

// Long Term Parking: a covered gallery runs round the end of the station that
// faces Terminal 1, under the guideway, and a covered footbridge leaves it on
// the right, where q is negative. Photos 19373, 44112 and 55573. The radius,
// the length of the bridge and its lift are estimates. The deck is lower than
// the real one, as the guideway of the scene stands closer to the ground.
const white=0xe4e7e6,rail=0xc3c8ca,glass=0x5f95a0,lining=tint(0xb9ccdc,1.9)
export const ringDeck=-4.6
const eaves=-2.5,cap=-2.1

/** A strip of covered deck between two lines of points in plan. */
function gallery(s:Shed,outer:[number,number][],inner:[number,number][],posts:(i:number)=>boolean,open:(t:number,q:number)=>boolean=()=>false){
  const p=([t,q]:[number,number],y:number):Spot=>[t,q,y]
  for(let i=0;i<outer.length-1;i++){
    const [a,b,c,d]=[outer[i],outer[i+1],inner[i+1],inner[i]]
    panel(s,'cement',p(a,ringDeck),p(b,ringDeck),p(c,ringDeck),p(d,ringDeck),0xa9aaa6)
    panel(s,'base',p(a,ringDeck-.5),p(b,ringDeck-.5),p(c,ringDeck-.5),p(d,ringDeck-.5),0x9a9c99)
    panel(s,'paint',p(a,eaves),p(b,eaves),p(c,eaves),p(d,eaves),lining)
    panel(s,'base',p(a,cap),p(b,cap),p(c,cap),p(d,cap),0xc9cdcd)
    for(const [side,[u,v]] of [[a,b],[d,c]].entries()){
      const way=!side&&open((u[0]+v[0])/2,(u[1]+v[1])/2),curb=ringDeck+(way?0:.16)
      panel(s,'base',p(u,ringDeck-.5),p(v,ringDeck-.5),p(v,curb),p(u,curb),white)
      panel(s,'base',p(u,eaves-.06),p(v,eaves-.06),p(v,cap),p(u,cap),white)
      // Joints of the cladding panels.
      bar(s,p(u,ringDeck-.5),p(u,ringDeck+.16),.012,0x9da3a5,'steel');bar(s,p(u,eaves-.06),p(u,cap),.012,0x9da3a5,'steel')
      if(way)continue
      panel(s,'glass',p(u,ringDeck+.2),p(v,ringDeck+.2),p(v,ringDeck+.88),p(u,ringDeck+.88),glass)
      for(const y of [.92,1.12])bar(s,p(u,ringDeck+y),p(v,ringDeck+y),.03,rail,'steel')
      bar(s,p(u,ringDeck+.1),p(u,ringDeck+1.12),.025,rail,'steel')
    }
    if(posts(i))pillar(s,'paint',a[0]+(d[0]-a[0])*.07,a[1]+(d[1]-a[1])*.07,ringDeck,eaves,.085,0xeceeec)
  }
}

export function parkingRing(s:Shed,from:number,to:number,w:number){
  const c=s.gap/2,n=26,reach=9.5,wide=4.2,t0=from-6.6,t1=t0+3.4
  const arc=(r:number,l:number)=>Array.from({length:n+1},(_,i):[number,number]=>{
    const e=i/n*Math.PI
    return [from-l*Math.sin(e),c-r*Math.cos(e)]
  })
  const outer=arc(w+.1,reach),inner=arc(w-wide,reach-wide)
  gallery(s,outer,inner,i=>i%3===1,(t,q)=>q<c&&t>t0&&t<t1)
  // The end walls of the hall under the guideway, with the way in on this side.
  for(const t of [from,to])panel(s,'base',[t,c-w,ringDeck],[t,c+w,ringDeck],[t,c+w,cap],[t,c-w,cap],white)
  for(let q=c-w+1.5;q<c+w;q+=1.5)mass(s,'steel',from-.02,q,(ringDeck+cap)/2,.02,cap-ringDeck,.02,0xa9afb1)
  mass(s,'base',from-.04,c,ringDeck+1.1,5.6,2.2,.06,0x22292e)
  for(const o of [-2.8,-1.4,0,1.4,2.8])mass(s,'paint',from-.08,c+o,ringDeck+1.1,.07,2.2,.06,0xc9cecf)
  mass(s,'paint',from-.12,c,ringDeck+2.0,5.6,.34,.08,0x2459a6)
  // White steel steps from the glazed rooms down beside the girders.
  for(const k of [-1,1]){
    const t=from-.75,high=s.f,q=(o:number)=>c+k*o,steps=11,rise=.19,run=.27,a=w-3
    mass(s,'base',t,q(a+.9),high-.08,1.8,.14,1.3,white)
    for(let i=0;i<steps;i++)mass(s,'base',t,q(a-(i+.5)*run),high-(i+1)*rise,run,.06,1.1,0xcfd4d5)
    const l=steps*run,y=high-steps*rise
    for(const u of [t-.62,t+.6]){
      bar(s,[u,q(a),high-.12],[u,q(a-l),y-.12],.09,white,'base')
      if(u>t)continue
      for(const h of [.55,1.05]){bar(s,[u,q(a+1.8),high+h],[u,q(a),high+h],.03,0xe8ebeb);bar(s,[u,q(a),high+h],[u,q(a-l),y+h],.03,0xe8ebeb)}
      for(const [o,v] of [[a+1.8,high],[a+.9,high],[a,high],[a-l/2,(high+y)/2],[a-l,y]])bar(s,[u,q(o),v-.1],[u,q(o),v+1.05],.03,0xe8ebeb)
    }
  }

  // Straight across the road to the car park: a glazed lift stands at the far end.
  const q1=c-25,m=9
  const line=(t:number)=>{
    const q0=c-w*Math.sqrt(1-((from-t)/reach)**2)
    return Array.from({length:m+1},(_,i):[number,number]=>[t,q0+(q1-q0)*i/m])
  }
  gallery(s,line(t0),line(t1),i=>i%2===1)
  const foot=(t:number,q:number)=>ground(s,t,q)-1
  const lift=q1-1.25,mid=(t0+t1)/2,low=foot(mid,lift),top=cap+.9
  mass(s,'glass',mid,lift,(low+top)/2,2.4,top-low,2.4,0x86a9a4)
  for(const u of [-1.2,1.2])for(const v of [-1.2,1.2])mass(s,'paint',mid+u,lift+v,(low+top)/2,.14,top-low,.14,0xdfe2e2)
  for(const y of [ringDeck,cap])mass(s,'paint',mid,lift,y,2.5,.16,2.5,0xdfe2e2)
  mass(s,'base',mid,lift,top+.1,2.8,.24,2.8,0xb8bdbf)
  // Broad square piers under the ring, slimmer ones under the bridge.
  for(const o of [-.55,.55]){
    const t=from-reach*.72,q=c+o*w,y=foot(t,q)
    mass(s,'cement',t,q,(y+ringDeck-.5)/2,1.5,ringDeck-.5-y,1.5,0xb3b4b0)
  }
  for(const q of [c-w-4,q1+1.4])for(const u of [t0+.7,t1-.7]){
    const y=foot(u,q)
    mass(s,'cement',u,q,(y+ringDeck-.5)/2,.6,ringDeck-.5-y,.6,0xb3b4b0)
  }
}
