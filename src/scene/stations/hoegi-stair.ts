import type {Batch} from '../geometry.ts'

// Covered stairs of Hoegi beside both long walls (#3707, #25645, #28508,
// #25646). They go down to the right of somebody who faces the building, under
// folded sheets on a glazed side, and end below an arched hood. Lengths are
// estimates from the photographs.
const outer=4.5,inner=.25,low=-1.7,brown=0x8d857b,white=0xd3d5d1,glass=0x587d88

/** `top` is where the stairs leave the hall, `x` the wall and s the street. */
export function hoegiStair(b:Batch,top:number,x:number,s:number,high:number,axis:(d:number)=>number,band?:string){
  // Right of the viewer is forward on the right side and back on the left.
  const way=s,flights=3,steps=19,rise=(high-low)/flights/steps,go=.3,rest=1.5
  const at=(t:number,u:number,y:number)=>b.coord(top+way*t,axis(top+way*t)+x+s*u,y)
  const nodes:[number,number][]=[[-1.2,high],[0,high]]
  for(let k=0;k<flights;k++){
    const [t,y]=nodes[nodes.length-1]
    for(let i=0;i<steps;i++){
      const d=top+way*(t+(i+.5)*go)
      b.box('granite',d,axis(d)+x+s*(inner+outer)/2,y-(i+.5)*rise-.1,outer-inner-.2,rise+.2,go+.02,0xaaa8a1)
    }
    nodes.push([t+steps*go,y-steps*rise])
    if(k<flights-1)nodes.push([t+steps*go+rest,y-steps*rise])
  }
  for(let k=1;k<nodes.length;k++){
    const [p,h]=nodes[k-1],[q,g]=nodes[k],n=Math.max(1,Math.round((q-p)/1.45)),last=k===nodes.length-1
    // Panels run from the street up to the sill of the glazed side.
    b.quad('front-panel',at(p,outer,low),at(q,outer,low),at(q,outer,g+.8),at(p,outer,h+.8),white,2.4)
    b.quad('steel',at(p,outer,h+.8),at(q,outer,g+.8),at(q,outer,g+2.5),at(p,outer,h+2.5),glass)
    for(let j=0;j<=n;j++){const t=p+(q-p)*j/n,y=h+(g-h)*j/n;b.rod('steel',at(t,outer+.03,y+.8),at(t,outer+.03,y+2.5),.045,0xcfd4d3)}
    b.rod('steel',at(p,outer+.03,h+1.35),at(q,outer+.03,g+1.35),.04,0xcfd4d3)
    if(q-p<2)b.quad('granite',at(p,inner,h),at(q,inner,g),at(q,outer,g),at(p,outer,h),0xaaa8a1,2.4)
    // Folded roof with a deep edge towards the street.
    const u=outer+.55
    b.quad('base',at(p,inner-.2,h+2.95),at(q,inner-.2,g+2.95),at(q,u,g+2.95),at(p,u,h+2.95),brown)
    b.quad('base',at(p,inner-.2,h+2.5),at(q,inner-.2,g+2.5),at(q,u,g+2.5),at(p,u,h+2.5),0xc9c8c2)
    b.quad('base',at(p,u,h+2.45),at(q,u,g+2.45),at(q,u,g+2.98),at(p,u,h+2.98),0x7c746b)
    if(!last&&q-p>2)b.box('lamp',top+way*(p+q)/2,axis(top+way*(p+q)/2)+x+s*2.4,(h+g)/2+2.44,1.1,.05,.14,0xeef2f4)
  }
  // Upper end, closed against the wall.
  const [e,y]=nodes[0]
  b.quad('front-panel',at(e,inner,low),at(e,outer,low),at(e,outer,y+2.95),at(e,inner,y+2.95),white,2.4)
  // Arched hood, whose curve faces the street.
  const foot=nodes[nodes.length-1][0],a=foot-2.6,z=foot+4.8,n=10,far=outer+1.3
  const arc=(i:number)=>[a+(z-a)*i/n,low+2.75+1.35*Math.sin(Math.PI*(.12+.88*i/n))] as const
  for(let i=0;i<n;i++){
    const [p,h]=arc(i),[q,g]=arc(i+1)
    b.quad('base',at(p,inner-.2,h+.5),at(q,inner-.2,g+.5),at(q,far,g+.5),at(p,far,h+.5),brown)
    b.quad('base',at(p,inner-.2,h),at(q,inner-.2,g),at(q,far,g),at(p,far,h),0xc9c8c2)
    b.quad('base',at(p,far,h-.05),at(q,far,g-.05),at(q,far,g+.55),at(p,far,h+.55),0x7c746b)
  }
  const [end,tip]=arc(n)
  b.quad('base',at(end,inner-.2,tip-.05),at(end,far,tip-.05),at(end,far,tip+.55),at(end,inner-.2,tip+.55),0x7c746b)
  for(const [t,u] of [[a+.5,outer+.7],[z-.8,outer+.7],[z-.8,inner+.5]] as const){
    const h=arc(Math.round((t-a)/(z-a)*n))[1]
    b.box('steel',top+way*t,axis(top+way*t)+x+s*u,(low+h)/2,.3,h-low,.3,0xa7a8a4)
  }
  b.box('lamp',top+way*(foot+1.6),axis(top+way*(foot+1.6))+x+s*2.4,low+3.88,1.4,.05,.2,0xeef2f4)
  if(!band)return
  // Blue name band over the way in, which faces along the wall.
  const d=top+way*(foot+.5),q=axis(d)+x+s*(inner+outer)/2
  b.box('paint',d,q,low+2.62,4,.5,.1,0x234f9c)
  b.face(band,d+way*.06,q,low+2.62,3.9,.455,way>0?Math.PI:0)
}

/** Stone piers and a low wall below the south side, which is open to the
 *  tracks (#3707, #25646). */
export function hoegiPiers(b:Batch,a:number,z:number,x:number,s:number,axis:(d:number)=>number,skip:readonly [number,number]){
  const n=Math.round((z-a)/8.6),top=6.46
  b.sweep('front-panel',a,z,[[x+s*.12,low],[x+s*.12,low+2.2]],white,2.4,8,axis)
  for(let i=0;i<=n;i++){
    const d=a+.9+(z-a-1.8)*i/n
    if(d>skip[0]&&d<skip[1])continue
    b.box('front-panel',d,axis(d)+x+s*.45,(low+top)/2,1.1,top-low,1.7,0xc6c5bd)
  }
}
