import {along,across,type Shed} from './arex-parts.ts'
import {bar,front,ground,mass,panel,pillar,title,type Spot} from './arex-hall-parts.ts'

// Yeongjong. The concourse crosses above the tracks. Sea-green passages with
// raking ends come down to both islands. The headhouse beside the bus stands
// has a rising roof, a pale frame and yellow-tinted glazing. The plan
// follows OSM 448456918; heights come from the photos.
const green=0x83aaa7,pale=0xdcdad2,floor=7.62,top=11.35
export function yeongjongHall(s:Shed){
  for(const {left,right} of s.aprons){
    const m=across(s,(left+right)/2)
    const a=-7.4,knee=2.4,z=28.6,w=2.35
    const low=(t:number)=>t<knee?5.05+(floor-.45-5.05)*Math.max(0,(t+1.5)/(knee+1.5)):floor-.45
    const high=(t:number)=>t<knee?5.3+(top-5.3)*(t-a)/(knee-a):top
    const cuts=[a,-1.5,knee,10,18,z]
    for(let i=1;i<cuts.length;i++){
      const t=cuts[i-1],u=cuts[i]
      for(const k of [-1,1]){
        const q=m+k*w
        panel(s,'base',[t,q,low(t)],[u,q,low(u)],[u,q,high(u)],[t,q,high(t)],green)
        panel(s,'base',[t,q-k*.1,low(t)],[u,q-k*.1,low(u)],[u,q-k*.1,high(u)-.1],[t,q-k*.1,high(t)-.1],0xdededa)
      }
      panel(s,'base',[t,m-w-.15,high(t)],[t,m+w+.15,high(t)],[u,m+w+.15,high(u)],[u,m-w-.15,high(u)],0x7b8387)
      panel(s,'base',[t,m-w,high(t)-.12],[t,m+w,high(t)-.12],[u,m+w,high(u)-.12],[u,m-w,high(u)-.12],0xe8e8e4)
      if(t>=knee)mass(s,'base',(t+u)/2,m,floor-.24,2*w,.42,u-t,0xb4b6b3)
    }
    // The concourse floor begins where the stairs arrive.
    for(const k of [-1,1]){
      const n=11
      for(let i=0;i<n;i++){
        const t=5.2+i*2.05,q=m+k*(w+.03)
        mass(s,'base',t,q,9.45,.06,1.36,1.86,0x3f565b)
        mass(s,'paint',t,q,9.45,.1,.06,1.86,0xe3e7e6)
        for(const o of [-.93,0,.93])mass(s,'paint',t+o,q,9.45,.1,1.36,.06,0xe3e7e6)
      }
      bar(s,[a+.4,m+k*(w+.02),5.5],[knee,m+k*(w+.02),top-.1],.05,0xc7d8d5)
    }
    for(let t=4;t<z;t+=4.1)mass(s,'lamp',t,m,high(t)-.2,.24,.05,1.5,0xf1f5f3)
  }
  // Cross concourse from the far island to the headhouse. Its columns keep
  // clear of the platforms and of all four tracks.
  const clear=(q:number)=>{const x=across(s,q);return x<-3.4||x>s.gap+3.4}
  const back=33.8,a=28.6,z=42.6,q0=Math.min(...s.aprons.map(p=>across(s,(p.left+p.right)/2)))-2.4,q1=back,mid=(a+z)/2,span=q1-q0
  mass(s,'cement',mid,(q0+q1)/2,floor-.3,span,.56,z-a,0xaeb0ac)
  mass(s,'base',mid,(q0+q1)/2,top+.22,span+.6,.36,z-a+.8,0xaeb5b8)
  for(const t of [a,z]){
    const step=3.52,n=Math.round(span/step)
    panel(s,'base',[t,q0,floor-.5],[t,q1,floor-.5],[t,q1,floor+.95],[t,q0,floor+.95],green)
    panel(s,'base',[t,q0,top-.75],[t,q1,top-.75],[t,q1,top+.1],[t,q0,top+.1],green)
    panel(s,'glass',[t,q0,floor+.95],[t,q1,floor+.95],[t,q1,top-.75],[t,q0,top-.75],0x86a2a5)
    for(let i=0;i<=n;i++)mass(s,'paint',t,q0+span*i/n,floor+1.95,.1,2.1,.12,0xe3e7e6)
    mass(s,'paint',t,(q0+q1)/2,floor+2.2,span,.06,.12,0xe3e7e6)
  }
  panel(s,'base',[a,q0,floor-.5],[z,q0,floor-.5],[z,q0,top+.1],[a,q0,top+.1],green)
  for(let q=back-1;q>q0+3;q-=11.2)if(clear(q))for(const t of [a+2,z-2])
    pillar(s,'paint',t,q,ground(s,t,q)-.4,floor-.5,.42,0xb9bab5)

  const u=11,v=45,face=48.4
  const roof=(t:number)=>t<39?11.6+3.4*(t-u)/(39-u):15-.6*(t-39)/(v-39)
  const base=(t:number)=>4.3+.6*(t-u)/(v-u)
  const cuts=[u,18,25,32,39,v]
  for(let i=1;i<cuts.length;i++){
    const t=cuts[i-1],o=cuts[i]
    const strip=(q:number,lo:(t:number)=>number,hi:(t:number)=>number,color:number,key='base')=>
      panel(s,key,[t,q,lo(t)],[o,q,lo(o)],[o,q,hi(o)],[t,q,hi(t)],color)
    panel(s,'base',[t,back-1,roof(t)+.45],[t,face+1.7,roof(t)+.45],[o,face+1.7,roof(o)+.45],[o,back-1,roof(o)+.45],0xa9afb1)
    panel(s,'base',[t,back-1,roof(t)-.1],[t,face+1.7,roof(t)-.1],[o,face+1.7,roof(o)-.1],[o,back-1,roof(o)-.1],0xe3e1da)
    strip(face+1.7,at=>roof(at)-.1,at=>roof(at)+.45,pale)
    strip(back,base,roof,pale)
    panel(s,'base',[t,back,base(t)],[t,face,base(t)],[o,face,base(o)],[o,back,base(o)],0xb8b7b0)
    strip(face,base,()=>floor+.35,pale)
    strip(face,at=>roof(at)-1,roof,pale)
    strip(face-.25,()=>floor+.35,at=>roof(at)-1,0xd3c98b,'glass')
    const n=Math.round((o-t)/1.25)
    for(let j=0;j<=n;j++){
      const at=t+(o-t)*j/n,h=roof(at)-1-floor-.35
      mass(s,'paint',at,face-.18,floor+.35+h/2,.14,h,.07,0xe9e5d0)
    }
    for(const f of [.33,.67])bar(s,[t,face-.16,floor+.35+(roof(t)-1.35-floor)*f],[o,face-.16,floor+.35+(roof(o)-1.35-floor)*f],.035,0xe9e5d0)
  }
  // Raking end frames close the body and lean out at the top.
  for(const [t,k] of [[u,-1],[v,1]] as const){
    const lo=base(t),hi=roof(t)
    panel(s,'base',[t,back,lo],[t,face,lo],[t+k*1.6,face+1.7,hi],[t+k*1.6,back-1,hi],pale)
    panel(s,'base',[t,face,lo],[t+k*-1.5,face,lo],[t,face+1.7,hi],[t+k*1.6,face+1.7,hi],pale)
    for(let j=0;j<5;j++)mass(s,'base',t+k*1.02,back+3+j*2.4,hi-2.2,1.9,.62,.2,0x4c5b5f)
  }
  for(const t of [15,24,33,42])for(const q of [back+2,face-2])
    pillar(s,'paint',t,q,ground(s,t,q)-.4,base(t),.42,0xc8c7c0)
  // Lift and ticket lobby below, and the long covered stair on the end.
  const y0=ground(s,28,42)
  mass(s,'base',28,back+4.5,(y0+base(28))/2,7,base(28)-y0+.3,15,0xc9c7bd)
  front(s,20,36,face-6.4,y0,y0+3.2,1.3,0x5f7a7b,0x737b7e)
  const foot:Spot=[74,39,ground(s,74,39)],w=2.6
  for(const k of [-1,1]){
    const q=foot[1]+k*w
    panel(s,'base',[v,q,floor-.6],[foot[0],q,foot[2]-.3],[foot[0],q,foot[2]+1.1],[v,q,floor+.9],pale)
    panel(s,'glass',[v,q,floor+.9],[foot[0],q,foot[2]+1.1],[foot[0],q,foot[2]+2.7],[v,q,floor+2.7],0x6d8486)
    for(let i=0;i<=12;i++){
      const t=v+(foot[0]-v)*i/12,y=floor+(foot[2]-floor)*i/12
      mass(s,'paint',t,q,y+1.85,.1,1.75,.08,0xdedcd2)
    }
  }
  panel(s,'base',[v-1,foot[1]-w-.4,floor+3.1],[v-1,foot[1]+w+.4,floor+3.1],[foot[0]+2,foot[1]+w+.4,foot[2]+2.7],[foot[0]+2,foot[1]-w-.4,foot[2]+2.7],0xb7bcbb)
  panel(s,'cement',[v,foot[1]-w,floor-.3],[v,foot[1]+w,floor-.3],[foot[0],foot[1]+w,foot[2]],[foot[0],foot[1]-w,foot[2]],0x969791)
  // Glazed footbridge from the far island across the expressway.
  const west=-70,mouth=q0
  mass(s,'base',30.4,(west+mouth)/2,floor-.35,mouth-west,.6,4.6,0xaeb0ac)
  mass(s,'base',30.4,(west+mouth)/2,top-.3,mouth-west,.3,5.2,0xaeb5b8)
  for(const t of [28.1,32.7]){
    panel(s,'base',[t,west,floor-.65],[t,mouth,floor-.65],[t,mouth,floor+.95],[t,west,floor+.95],green)
    panel(s,'glass',[t,west,floor+.95],[t,mouth,floor+.95],[t,mouth,top-.4],[t,west,top-.4],0x86a2a5)
    const n=Math.round((mouth-west)/3.4)
    for(let i=0;i<=n;i++)mass(s,'paint',t,west+(mouth-west)*i/n,floor+1.7,.1,3.2,.12,0xe3e7e6)
  }
  for(const q of [-36.5,-55.5])if(clear(q))
    pillar(s,'paint',30.4,q,ground(s,30.4,q)-.5,floor-.6,.75,0xb5b3aa)
  const gate=ground(s,28,-73.5)
  mass(s,'base',28,-73.5,(gate-.4+top+.6)/2,7,top+1-gate,37,pale)
  for(const y of [gate+2.2,floor+1.6])for(let t=13;t<44;t+=5)mass(s,'base',t,-77.05,y,.1,1.7,3.6,0x4f676b)
  mass(s,'base',28,-73.5,top+.75,8,.3,38,0x8f979a)
  // Covered walk along the bus stands.
  for(let t=8;t<=48;t+=8){
    const q=face+4.4,y=ground(s,t,q)
    pillar(s,'paint',t,q,y-.3,y+3.1,.13,0x8b8f8e)
    s.b.box('paint',along(s,t),across(s,q),y+3.12,4.6,.2,.16,0x8b8f8e)
    if(t<48)panel(s,'base',[t,q-2.4,y+3.3],[t,q+2.4,y+3.45],[t+8,q+2.4,ground(s,t+8,q)+3.45],[t+8,q-2.4,ground(s,t+8,q)+3.3],0x9a9d99)
  }
  title(s,34,face+.05,10.9,7,1)
}
