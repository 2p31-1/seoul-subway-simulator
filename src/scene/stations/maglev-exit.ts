import {across,along,type Shed} from './arex-parts.ts'
import {bar,ground,mass,panel,type Spot} from './arex-hall-parts.ts'
import {exitCourt} from './maglev-ground.ts'

// The way in from the pavement is alike at every maglev stop but the terminal:
// broad stone steps next to the station wall and an escalator outside them,
// under a sloping roof of white panels and blue glass, with a flat porch on
// white posts and a long blue name board. Photos 44079, 44082, 44119, 43237,
// 43805, 43810 and 44044. Paradise City has two escalators (43802). Widths, heights and the pitch are estimates.
const white=0xe3e4e0,trim=0xc4c8c8,sky=0x86b4d4,green=0x86b3a6

export function maglevExit(s:Shed,side:(o:number)=>number,top:number,under:number,sign:string,lift:boolean,out=lift?3:0){
  const twin=s.st.stop.code==='104',wide=twin?6.45:5.2
  // The steps move out to clear a lift, or a road along the wall.
  const x=(o:number)=>side(o+out)
  const {b}=s,low=ground(s,top-8,x(2.6)),drop=under-low,run=Math.max(3,drop*1.75),foot=top-run
  const p=(t:number,o:number,y:number):Spot=>[t,x(o),y]
  const at=(e:number)=>top-run*e,h=(e:number)=>under-drop*e,head=2.75
  const porch=foot-3.6,back=top+2,eave=low+head

  exitCourt(s,x,top,porch,out)
  // Steps by the wall, escalator outside, a pale kerb between them.
  const n=Math.max(2,Math.round(drop/.17))
  for(let i=0;i<n;i++)mass(s,'cement',at((i+.5)/n),x(1.65),h((i+1)/n)-.1,2.5,.2,run/n+.02,0xa09f98)
  for(const o of twin?[4.15,5.4]:[4.15])for(let i=0;i<n;i++)mass(s,'base',at((i+.5)/n),x(o),h((i+1)/n)-.1,1,.2,run/n+.02,0x34383b)
  for(const o of twin?[3.55,4.775,6]:[3.55,4.75]){
    panel(s,'glass',p(top,o,under+.1),p(foot,o,low+.1),p(foot,o,low+1),p(top,o,under+1),0x3f8f7a)
    panel(s,'base',p(top,o,under-.25),p(foot,o,low-.1),p(foot,o,low+.12),p(top,o,under+.12),trim)
    bar(s,p(top,o,under+1.02),p(foot,o,low+1.02),.045,0x1c1f21);bar(s,p(foot,o,low+1.02),p(foot-.7,o,low+1),.045,0x1c1f21)
    mass(s,'glass',foot-.35,x(o),low+.55,.03,.9,.7,0x3f8f7a)
  }
  for(const o of [.42,2.92])bar(s,p(top,o,under+.95),p(foot,o,low+.95),.035,trim,'steel')

  // Both sides: a deep white string below, panes above it and a white eave.
  for(const o of [.15,wide]){
    panel(s,'base',p(back,o,under-.75),p(top,o,under-.75),p(top,o,under+.3),p(back,o,under+.3),white)
    panel(s,'base',p(top,o,under-.75),p(foot+.6,o,low-.1),p(foot,o,low+.3),p(top,o,under+.3),white)
    panel(s,'glass',p(back,o,under+.3),p(top,o,under+.3),p(top,o,under+head-.39),p(back,o,under+head-.39),green)
    panel(s,'glass',p(top,o,under+.3),p(foot,o,low+.3),p(foot,o,eave-.39),p(top,o,under+head-.39),green)
    const line:[number,number][]=[[back,under+head],[top,under+head],[foot,eave],[porch,eave]]
    for(let i=0;i<3;i++){
      const [[a,y],[c,v]]=[line[i],line[i+1]],l=i===2?.62:.38
      panel(s,'base',p(a,o,y-(i===2?.62:.38)),p(c,o,v-l),p(c,o,v+.12),p(a,o,y+.12),white)
    }
    const m=Math.max(2,Math.round(run/1.5))
    for(let i=0;i<=m;i++)bar(s,p(at(i/m),o,h(i/m)+.25),p(at(i/m),o,h(i/m)+head),.05,trim)
    bar(s,p(top,o,under+1.35),p(foot,o,low+1.35),.03,trim)
    // Low rail with panes round the porch.
    panel(s,'glass',p(foot,o,low+.2),p(porch+1.1,o,low+.2),p(porch+1.1,o,low+.95),p(foot,o,low+.95),green)
    bar(s,p(foot,o,low+1.02),p(porch+1.1,o,low+1.02),.03,trim,'steel')
  }
  // Roof: a strip of blue glass across every second panel of the slope.
  const strips=Math.max(4,2*Math.round(run/1.7))
  for(let i=0;i<strips;i++){
    const e=i/strips,g=(i+1)/strips,glass=i%2===1
    panel(s,'base',p(at(e),.15,h(e)+head+.1),p(at(g),.15,h(g)+head+.1),p(at(g),wide,h(g)+head+.1),p(at(e),wide,h(e)+head+.1),glass?sky:white)
    if(glass)for(const o of twin?[1.4,2.7,4,5.3]:[1.4,2.7,4])bar(s,p(at(e),o,h(e)+head+.12),p(at(g),o,h(g)+head+.12),.03,white)
  }
  for(const [a,c,y] of [[back,top,under],[foot,porch,low]] as const){
    panel(s,'base',p(a,.15,y+head+.1),p(c,.15,y+head+.1),p(c,wide,y+head+.1),p(a,wide,y+head+.1),white)
    if(y===low)panel(s,'paint',p(a,.15,y+head-.5),p(c,.15,y+head-.5),p(c,wide,y+head-.5),p(a,wide,y+head-.5),0xb9c6cb)
  }
  // Landing outside the concourse, with its dark way in.
  mass(s,'cement',(back+top)/2,x(wide/2+.1),under-.1,wide-.1,.2,back-top,0xa7a9a5)
  mass(s,'base',(back+top)/2,side(.12),under+1.1,.04,2.2,1.7,0x272d31)

  // Porch: two shallow steps, three posts in front and the name above them.
  mass(s,'cement',(foot+porch)/2-.1,x(wide/2+.1),low-.35,wide+.5,.75,foot-porch+.5,0xb0aea6)
  mass(s,'cement',(foot+porch)/2-.25,x(wide/2+.1),low-.5,wide+1.1,.75,foot-porch+1.3,0xb7b4ab)
  mass(s,'cement',porch+.3,x(wide/2+.1),low+.03,wide,.02,.3,0xd9a92c)
  for(const o of [.32,3.24,wide-.17])mass(s,'base',porch+.45,x(o),low+(head-.5)/2,.17,head-.5,.17,0xeceeea)
  for(const o of [.32,wide-.17])mass(s,'base',foot-.3,x(o),low+(head-.5)/2,.14,head-.5,.14,0xeceeea)
  mass(s,'base',porch,x(wide/2+.08),eave-.25,wide+.3,.76,.12,white)
  mass(s,'base',porch-.1,x(wide/2+.08),eave-.02,4.1,.86,.14,0x1f62c4)
  b.face(sign,along(s,porch-.18),across(s,x(wide/2+.08)),eave-.02,4,.8,b.course.dir>0?0:Math.PI)
  // Yellow and black tape on the posts of the escalators, 43802 and 43237.
  for(const o of twin?[3.24,6.28]:[3.24])for(let i=0;i<5;i++)mass(s,'paint',porch+.36,x(o),low+1.3+i*.2,.18,.1,.02,i%2?0x1d1f20:0xe0b325)
  // A small blue blade points to the platforms from the outer corner.
  mass(s,'base',porch+.3,x(wide+.85),eave-.62,1.3,.34,.1,0x2f7fd0)
  if(out){
    // The landing reaches back to the wall.
    for(const [y,h,color] of [[under-.22,1.06,white],[under+head,.24,white]] as const)mass(s,'base',(back+top)/2,side(out/2+.1),y,out+.2,h,back-top,color)
    panel(s,'glass',[top,side(.05),under+.3],[top,x(.15),under+.3],[top,x(.15),under+1.2],[top,side(.05),under+1.2],green)
    panel(s,'glass',[back,side(.05),under+.3],[back,x(.15),under+.3],[back,x(.15),under+head-.1],[back,side(.05),under+head-.1],green)
  }
  if(!lift)return

  // Glazed lift up to the landing: photos 43805 and 44044.
  const t=top-1.35,q=side(1.55),roof=s.f+1.2,base=low-.6
  mass(s,'glass',t,q,(base+roof)/2,2.5,roof-base,2.5,0x4b95bd)
  mass(s,'glass',t,q,(base+roof)/2,2.3,roof-base,2.3,0x3a7fa8)
  for(const u of [-1.25,1.25])for(const v of [-1.25,1.25])mass(s,'base',t+u,q+v,(base+roof)/2,.16,roof-base,.16,0xdfe3e4)
  for(let y=low+2.3;y<roof-.5;y+=1.5)mass(s,'base',t,q,y,2.62,.1,2.62,0xdfe3e4)
  mass(s,'base',t,q,roof+.12,2.8,.5,2.8,0xd3d8da)
  mass(s,'steel',t-1.27,q,low+1.05,1.2,2.1,.06,0xaeb6ba)
}
