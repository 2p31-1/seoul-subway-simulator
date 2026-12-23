import type {Batch} from '../geometry.ts'
import type {Site} from './exit-form.ts'
import {ring} from './gurae-ring.ts'

// Street exits that share their shape with no other station.
// Local u runs across the mouth and v into the exit. Sizes are estimates from
// people, steps and handrails. See docs/seoul-exit-shape.md.
type Exit={width:number,length:number,apron:number[]}
export type Single='tube'|'shell'|'court'|'ring'

export function singleExit(b:Batch,e:Exit,s:Site,kind:Single){
  if(kind==='ring')return ring(b,s)
  ;(kind==='tube'?tube:kind==='shell'?shell:court)(b,e,s)
}

/** Dongjak 6: a level glass barrel behind a broad ring of dull metal, on low
 * walls clad in the same metal. Photo 24856. */
function tube(b:Batch,e:Exit,s:Site){
  const front=-e.length/2,back=e.length/2,n=14,m=7,ring=.42,foot=.95,crown=3.25,metal=0x9a958b
  const at=(i:number,v:number,inner=0)=>{
    const t=Math.PI*i/n
    return s.point((e.width/2+.06-inner)*Math.cos(t),foot+(crown-foot-inner)*Math.sin(t),v)
  }
  const thick=.26
  for(let i=0;i<n;i++){
    b.quad('steel',at(i,front),at(i+1,front),at(i+1,front,thick),at(i,front,thick),metal,1.2)
    b.quad('steel',at(i,front),at(i,front+ring),at(i+1,front+ring),at(i+1,front),metal,1.2)
    b.quad('steel',at(i,front,thick),at(i+1,front,thick),at(i+1,front+ring,thick),at(i,front+ring,thick),metal,1.2)
    for(let k=0;k<m;k++){
      const v0=front+ring+(back-front-ring)*k/m,v1=front+ring+(back-front-ring)*(k+1)/m
      b.quad('glass',at(i,v0,.04),at(i,v1,.04),at(i+1,v1,.04),at(i+1,v0,.04),0x8fb3b1)
      b.rod('steel',at(i,v1-.05,.08),at(i+1,v1-.05,.08),.045,0x2c3133)
    }
    // The far end is closed with glass.
    b.quad('glass',s.point(0,foot,back-.04),at(i,back-.04,.06),at(i+1,back-.04,.06),s.point(0,foot,back-.04),0x8fb3b1)
  }
  for(const i of [3,7,11])b.rod('steel',at(i,front+ring,.08),at(i,back-.05,.08),.03,0x2c3133)
  for(const side of [-1,1]){
    s.box('steel',side*(e.width/2-.09),foot/2,front+ring/2,.3,foot,ring,metal)
    s.box('steel',side*(e.width/2+.03),foot/2,(front+ring+back)/2,.05,foot,back-front-ring,metal)
  }
}

/** National Assembly 6: a dark lattice shell under a green copper roof. It
 * spreads over the pavement at the mouth, like the cap of a mushroom, and
 * draws in behind it. Pale stone horns stand at its feet. Photo 19636. */
function shell(b:Batch,e:Exit,s:Site){
  const front=-e.length/2-Math.min(1.1,e.apron[2]-.4),back=e.length/2,n=12,m=8,edge=e.width/2-.13
  const reach=Math.min(1.25,...e.apron.slice(0,2)),dark=0x262b2c,copper=0x86aa9c
  const ease=(v:number)=>((back-v)/(back-front))**1.7
  // Across the roof from -1 to 1. The rim is lower than the crown.
  const at=(k:number,v:number,up=0)=>{
    const t=ease(v),half=edge+.12+reach*t,crown=2.75+1.35*t,rim=2.4+.6*t
    return s.point(half*k,rim+(crown-rim)*Math.cos(k*Math.PI/2)**.85+up,v)
  }
  for(let j=0;j<m;j++){
    const v0=front+(back-front)*j/m,v1=front+(back-front)*(j+1)/m
    for(let i=0;i<n;i++){
      const k0=-1+2*i/n,k1=-1+2*(i+1)/n
      b.quad('base',at(k0,v0,.2),at(k0,v1,.2),at(k1,v1,.2),at(k1,v0,.2),copper,1.2)
      b.quad('base',at(k1,v0),at(k1,v1),at(k0,v1),at(k0,v0),dark,1.2)
      // Small lozenges fill the vault.
      if(j<m-2){b.rod('steel',at(k0,v0,-.04),at(k1,v1,-.04),.028,0x4a5152);b.rod('steel',at(k1,v0,-.04),at(k0,v1,-.04),.028,0x4a5152)}
      if(!j)b.quad('base',at(k0,v0),at(k1,v0),at(k1,v0,.2),at(k0,v0,.2),0x6f9a8c)
    }
    for(const side of [-1,1]){
      b.quad('base',at(side,v0),at(side,v1),at(side,v1,.2),at(side,v0,.2),0x6f9a8c)
      // Crossing ribs climb from the wall to the rim.
      const w0=Math.max(-e.length/2+.35,v0),w1=Math.min(back-.1,v1+.5)
      const low=(v:number)=>s.point(side*edge,1.03,v)
      b.rod('steel',low(w0),at(side*.93,v1),.055,dark);b.rod('steel',low(w1),at(side*.93,v0),.055,dark)
    }
  }
  for(const k of [-.55,.55])b.rod('steel',at(k,front,-.1),at(k,back,-.1),.075,dark)
  for(const side of [-1,1]){
    const v=-e.length/2-.12,u=side*(edge+.02)
    b.rod('base',s.point(u,-.4,v-.22),s.point(u,1.02,v+.3),.22,0xe3e1da)
    s.box('base',u,.5,v+.55,.4,1.0,.8,0xe3e1da)
    // Round lamps under the front of the vault.
    b.rod('lamp',at(side*.42,front+.25,-.16),at(side*.42,front+.25,-.05),.12,0xf4f2ea)
  }
}

/** Hanseong Baekje 2: walls of warm sandstone behind the escalators, a screen
 * of close white fins on the left and a flat roof of white slats. Photo 27230. */
function court(b:Batch,e:Exit,s:Site){
  const front=-e.length/2,back=e.length/2,u=e.width/2-.1,top=2.95,white=0xe9ebe8,sand=[0xb9a27f,0xab9472,0xc4ae8b]
  // Courses of long blocks, each in a slightly different shade.
  for(let i=0;i<7;i++){
    const h=(i+.5)*top/7
    s.box('base',-u,h,.35,.24,top/7-.012,e.length-.7,sand[i%3])
    s.box('base',0,h,back-.13,e.width-.24,top/7-.012,.22,sand[(i+1)%3])
  }
  const n=Math.round(e.length/.42)
  for(let i=0;i<=n;i++)s.box('paint',u,1.98,front+.08+(e.length-.16)*i/n,.2,1.9,.06,white)
  b.quad('glass',s.point(u,1.05,front+.1),s.point(u,1.05,back-.1),s.point(u,top,back-.1),s.point(u,top,front+.1),0xc9dbd6)
  for(const side of [-1,1])s.box('paint',side*u,top+.09,0,.24,.18,e.length,white)
  for(const v of [front+.1,back-.1])s.box('paint',0,top+.09,v,e.width,.18,.2,white)
  for(let i=1;i<n;i++)s.box('paint',0,top+.07,front+.08+(e.length-.16)*i/n,e.width-.3,.13,.06,white)
  b.quad('glass',s.point(-u,top+.19,front),s.point(-u,top+.19,back),s.point(u,top+.19,back),s.point(u,top+.19,front),0xc9dbd6)
  s.box('rubber',0,2.66,front+.55,.3,.42,.08,0x1d2022)
}
