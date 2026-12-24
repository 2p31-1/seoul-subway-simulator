import {across,along,type Shed} from './arex-parts.ts'
import {bar,ground,mass,panel,type Spot} from './arex-hall-parts.ts'

// Yongyu, exit 2: a paved footbridge leaves the concourse on the road side,
// turns along the station wall and slopes down to the pavement between rails
// with teal panes and bent lamp posts. A flat canopy with a sky-blue board
// covers its head. Photos 44058, 44061 and 44063. The length, the bend and
// the gradient are estimates.
const rail=0xb4babc,pane=0x5fa0a0,white=0xe3e4e0
export function maglevRamp(s:Shed,side:(o:number)=>number,top:number,under:number,sign:string){
  const {b}=s,n=26,wide=3.4,run=30
  // Out from the wall, round a bend, then along it away from the terminal.
  const axis=(e:number):[t:number,o:number]=>{
    if(e<.2)return [top,.1+e/.2*4.4]
    const u=(e-.2)/.8,bend=Math.min(1,u/.22)
    return [top+u*run,4.5+1.7*Math.sin(bend*Math.PI/2)+1.3*Math.sin(u*Math.PI)]
  }
  const low=ground(s,axis(1)[0],side(axis(1)[1]))
  const y=(e:number)=>under+(low+.05-under)*Math.max(0,(e-.3)/.7)
  const edge=(e:number,k:number):[number,number]=>{
    const [t,o]=axis(e),[a,p]=axis(Math.max(0,e-.03)),[c,q]=axis(Math.min(1,e+.03)),l=Math.hypot(c-a,q-p)||1
    return [t-k*wide/2*(q-p)/l,o+k*wide/2*(c-a)/l]
  }
  const at=(e:number,k:number,h:number):Spot=>{const [t,o]=edge(e,k);return [t,side(o),y(e)+h]}
  for(let i=0;i<n;i++){
    const e=i/n,g=(i+1)/n
    panel(s,'cement',at(e,-1,0),at(e,1,0),at(g,1,0),at(g,-1,0),0xa9a69e)
    panel(s,'cement',at(e,-1,-.5),at(e,1,-.5),at(g,1,-.5),at(g,-1,-.5),0x8f918e)
    panel(s,'paint',at(e,-.08,.012),at(e,.08,.012),at(g,.08,.012),at(g,-.08,.012),0xd9a62e)
    for(const k of [-1,1]){
      panel(s,'base',at(e,k,-.55),at(g,k,-.55),at(g,k,.14),at(e,k,.14),white)
      if(e<.04)continue
      panel(s,'glass',at(e,k*.98,.2),at(g,k*.98,.2),at(g,k*.98,.8),at(e,k*.98,.8),pane)
      for(const h of [.88,1.1])bar(s,at(e,k*.98,h),at(g,k*.98,h),.03,rail,'steel')
      bar(s,at(e,k*.98,.1),at(e,k*.98,1.1),.028,rail,'steel')
    }
    // Lamps bend in over the way from alternate sides.
    if(i>8&&i%4===1)for(const k of [-1,1]){
      const p=at(e,k*1.02,0),v=at(e,k*.72,0),h=3.7
      bar(s,[p[0],p[1],p[2]-.3],[p[0],p[1],p[2]+h],.05,0x5b6062)
      bar(s,[p[0],p[1],p[2]+h],[(p[0]+v[0])/2,(p[1]+v[1])/2,p[2]+h+.25],.04,0x5b6062)
      bar(s,[(p[0]+v[0])/2,(p[1]+v[1])/2,p[2]+h+.25],[v[0],v[1],p[2]+h+.1],.04,0x5b6062)
      mass(s,'paint',v[0],v[1],p[2]+h+.04,.5,.1,.5,0x4d5254);mass(s,'lamp',v[0],v[1],p[2]+h-.02,.36,.04,.36,0xfff2dc)
    }
    // Columns while the deck is still off the ground.
    if(i%6===3){
      const [t,o]=axis(e),foot=ground(s,t,side(o))-.8,head=y(e)-.5
      if(head>foot+1.1)mass(s,'cement',t,side(o),(foot+head)/2,1,head-foot,1,0xb0b1ad)
    }
  }
  // Canopy over the head of the bridge, with the name toward the road.
  const roof=under+2.95,far=6.4
  panel(s,'base',[top-2.6,side(.1),roof],[top+2.6,side(.1),roof],[top+2.6,side(far),roof],[top-2.6,side(far),roof],white)
  panel(s,'paint',[top-2.5,side(.1),roof-.35],[top+2.5,side(.1),roof-.35],[top+2.5,side(far-.1),roof-.35],[top-2.5,side(far-.1),roof-.35],0xaeb9bd)
  mass(s,'base',top,side(far),roof-.2,.12,.8,5.3,white)
  for(const k of [-1,1]){
    panel(s,'base',[top+k*2.6,side(.1),roof-.6],[top+k*2.6,side(far),roof-.6],[top+k*2.6,side(far),roof+.2],[top+k*2.6,side(.1),roof+.2],white)
    for(const o of [.5,far-.25])mass(s,'base',top+k*2.4,side(o),(under+roof)/2-.2,.18,roof-under-.2,.18,0xeceeea)
  }
  mass(s,'base',top,side(far+.1),roof+.05,.12,.86,3.9,0x3fa9d6)
  const facing=side(1)>side(0)?1:-1
  b.face(sign,along(s,top),across(s,side(far+.18)),roof+.05,3.8,.76,facing*b.course.dir*Math.PI/2)
  mass(s,'base',top,side(.12),under+1.15,.04,2.3,3.2,0x272d31)
}
