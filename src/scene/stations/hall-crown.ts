import type * as T from 'three'
import type {Batch} from '../geometry.ts'
import {airOutlet} from './platform-form.ts'

// Ticket halls of the Byeollae extension of Line 8 (2024) have one large
// feature in the ceiling over the open area:
// louver  Byeollae, blue slats and short tubes in a broad oval
// halo    Dasan and Jangja Lake Park, an oval recess with a lit rim
// drop    Donggureung, a disc of downlights round the head of one column
// rings   Amsa History Park, hoops of light under an open black ceiling
// well    Hanam City Hall on Line 5, a plain blue-grey round recess with panel lights
// Shapes from photographs, sizes are estimates. See docs/seoul-concourse.md.
export type Crown='louver'|'halo'|'drop'|'rings'|'well'
export const crowns:readonly Crown[]=['louver','halo','drop','rings','well']
export type Oval={d:number,x:number,/** Half length and half width. */rd:number,rx:number}
/** Where the feature lies, halfway between the gates and the exits. */
export function crownOval(kind:Crown,gate:number,z:number,left:number,right:number):Oval{
  const d=(gate+z)/2+.4,x=(left+right)/2,half=(right-left)/2
  const r=Math.min(half-1.1,kind==='louver'?6.4:5.2)
  return {d,x,rd:Math.min(kind==='louver'?6.4:5.2,(z-gate)/2-2.6),rx:r}
}
export const inOval=(o:Oval,d:number,x:number,m=0)=>((d-o.d)/(o.rd+m))**2+((x-o.x)/(o.rx+m))**2<1
const parts=36
const rim=(o:Oval,k=1)=>Array.from({length:parts+1},(_,i)=>{
  const t=Math.PI*2*i/parts
  return [o.d-Math.cos(t)*o.rd*k,o.x+Math.sin(t)*o.rx*k] as const
})
/** Panels round the oval in short lengths. They stop short of it, by less
 * than the width of the plain ring that closes the edge. */
export function crownCeiling(o:Oval,a:number,z:number,left:number,right:number,emit:(u:number,v:number,l:number,r:number)=>void){
  emit(a,o.d-o.rd,left,right);emit(o.d+o.rd,z,left,right)
  for(let i=0;i<parts;i++){
    const u=-Math.cos(Math.PI*i/parts),v=-Math.cos(Math.PI*(i+1)/parts)
    const w=o.rx*Math.sqrt(1-(u*v<0?0:Math.min(u*u,v*v)))
    emit(o.d+u*o.rd,o.d+v*o.rd,left,o.x-w);emit(o.d+u*o.rd,o.d+v*o.rd,o.x+w,right)
  }
}
export function hallCrown(b:Batch,kind:Crown,o:Oval,h:number,color:number,panel:number,clear:(d:number)=>boolean){
  const at=(d:number,x:number,up:number)=>b.coord(d,x,h+up)
  const ring=(key:string,k0:number,h0:number,k1:number,h1:number,c:number,flip=false)=>{
    const p=rim(o,k0),q=rim(o,k1)
    for(let i=0;i<parts;i++){
      const s=[at(...p[i],h0),at(...p[i+1],h0),at(...q[i+1],h1),at(...q[i],h1)] as const
      if(flip)b.quad(key,s[3],s[2],s[1],s[0],c);else b.quad(key,...s,c)
    }
  }
  // Seen from below, as a strip per pair of rim points.
  const disc=(key:string,k:number,up:number,c:number,tile=1)=>{
    const p=rim(o,k),m=(l:number)=>2*o.x-l
    for(let i=0;i<parts/2;i++){
      const [u,x]=p[i],[v,q]=p[i+1]
      b.quad(key,at(u,m(x),up),at(u,x,up),at(v,q,up),at(v,m(q),up),c,tile)
    }
  }
  if(kind==='louver'||kind==='halo'||kind==='well')ring('base',1,-.003,1.13,-.003,panel)
  if(kind==='louver'){
    ring('paint',1,0,1,.42,color,true)
    disc('base',1,.42,0x16283f)
    const pitch=.42
    for(let i=0,d=o.d-o.rd+.24;d<o.d+o.rd-.1;i++,d+=pitch){
      const w=o.rx*Math.sqrt(Math.max(0,1-((d-o.d)/o.rd)**2))
      if(w<.4)continue
      b.box('paint',d,o.x,h+.13,2*w,.24,.07,color)
      // Short tubes hang between every third pair of slats, out of step.
      if(i%3===1)for(let x=o.x-w+.7+(i%2)*.8;x<o.x+w-.7;x+=2)b.box('lamp',d+pitch/2,x,h+.07,1.1,.05,.07,0xeef4ff)
    }
  }else if(kind==='halo'){
    ring('lamp',1,0,1,.2,0xf2f5ff,true)
    ring('ceiling-panel',1,.2,.9,.2,0xe9e9e6,true);ring('lamp',.9,.2,.9,.28,0xf2f5ff,true)
    disc('ceiling-panel',.9,.28,color,4.8)
    for(let i=0;i<10;i++){
      const t=Math.PI*(i+.5)/5
      b.pole('lamp',o.d+Math.cos(t)*o.rd*.62,o.x+Math.sin(t)*o.rx*.62,h+.27,.07,.02,0xf2f5ff)
    }
  }else if(kind==='well'){
    ring('paint',1,0,1,.4,color,true)
    disc('ceiling-panel',1,.4,color,4.8)
    const grid=(k:string,d:number,x:number,w:number,up:number,c:number)=>
      b.quad(k,at(d-w,x-w,up),at(d-w,x+w,up),at(d+w,x+w,up),at(d+w,x-w,up),c)
    for(let i=-2;i<=2;i++)for(let j=-2;j<=2;j++){
      const d=o.d+i*2.1,x=o.x+j*2.1
      if(!inOval(o,d,x,-.6))continue
      grid('steel',d,x,.33,.385,0xc6c9c8);grid('lamp',d,x,.29,.375,0xe8f0ff)
    }
  }else if(kind==='drop'){
    const low=-.3
    ring('paint',1,low,1,0,0xdfe0e0);ring('paint',.48,low,.48,0,0xf4f4f2,true)
    ring('paint',1,low,.48,low,color,true);ring('lamp',.5,low+.12,.46,low+.12,0xf2f5ff,true)
    for(const [k,n] of [[.9,18],[.72,14],[.57,10]])for(let i=0;i<n;i++){
      const t=Math.PI*2*(i+(k===.72?.5:0))/n
      b.pole('lamp',o.d+Math.cos(t)*o.rd*k,o.x+Math.sin(t)*o.rx*k,h+low-.006,.075,.02,0xf2f5ff)
    }
    // Stepped head of the column.
    for(const [r,s,t] of [[.72,-.62,.07],[.84,-.52,.07],[.96,-.42,.07],[1.1,-.32,.07]])b.pole('paint',o.d,o.x,h+s,r,t,0xe6e6e4)
  }else{
    const hoop=(d:number,x:number,r:number)=>{
      const n=20,p=(i:number)=>at(d+Math.cos(i/n*Math.PI*2)*r,x+Math.sin(i/n*Math.PI*2)*r,-.42)
      for(let i=0;i<n;i++)b.rod('lamp',p(i),p(i+1),.03,0xf4f6ff)
      for(let i=0;i<3;i++){const q=p(i*n/3);b.rod('rubber',q,q.clone().setY(q.y+.42),.008,0x2a2a2c)}
    }
    let i=0
    for(let d=o.d-o.rd-10;d<o.d+o.rd+1;d+=3.7)for(const u of [-.68,0,.68]){
      const x=o.x+u*(o.rx+.6)+(i%2?.5:-.5),r=[1.25,.85,1.05][i++%3]
      if(clear(d))hoop(d,x,r)
    }
    for(let x=o.x-o.rx;x<=o.x+o.rx+.1;x+=2.1)b.pipe('steel',o.d-o.rd-9,o.d+o.rd+2,x,h-.16,.05,0x3c3d3f)
  }
}

/** A shallow barrel along the hall between its two rows of columns, `rise`
 * high, with a steel beam and a line of light along both sides. */
export function barrel(b:Batch,a:number,z:number,left:number,right:number,top:number,rise:number,color:T.Color){
  const n=14,foot=.26,mid=(left+right)/2,half=(right-left)/2
  const p=(i:number):[number,number]=>[mid-Math.cos(Math.PI*i/n)*half,top+foot+Math.sin(Math.PI*i/n)**.8*(rise-foot)]
  // Brighter towards the lamps behind the beams.
  for(let i=0;i<n;i++)b.sweep('ceiling-panel',a,z,[p(i),p(i+1)],color,1.2,1.5,undefined,()=>2.1+.9*Math.abs(1-(i+.5)/n*2)**2)
  for(const [x,s] of [[left,1],[right,-1]] as const){
    b.sweep('steel',a,z,s>0?[[x,top-.12],[x+.06,top-.12],[x+.06,top+foot]]:[[x-.06,top+foot],[x-.06,top-.12],[x,top-.12]],0x8f9193)
    b.sweep('lamp',a,z,s>0?[[x+.065,top+foot-.06],[x+.065,top+foot]]:[[x-.065,top+foot],[x-.065,top+foot-.06]],0xfff4e2)
  }
  const down=b.course.layoutSign(a)>0
  for(const [d,s] of [[a,1],[z,-1]] as const)for(let i=0;i<n;i++){
    const [x,h]=p(i),[u,k]=p(i+1),q=[b.coord(d,x,top),b.coord(d,u,top),b.coord(d,u,k),b.coord(d,x,h)] as const
    if(s>0!==down)b.quad('base',q[0],q[1],q[2],q[3],0xd9d2c4);else b.quad('base',q[3],q[2],q[1],q[0],0xd9d2c4)
  }
}

/** Height of the flat tops above the ridges. */
export const cofferRise=.38
/** Square pyramids sunk in a pale concrete ceiling, with a vent in every other
 * flat top. The tubes hang from the ridges between them, three metres apart
 * from the gates on. Photographs 26064 and 33943 of Godeok. */
export function coffers(b:Batch,a:number,z:number,gate:number,left:number,right:number,top:number,color:T.Color,panels:(u:number,v:number,l:number,r:number)=>void){
  const n=Math.max(3,Math.round((right-left)/2.8)),wide=(right-left)/n,ridge=.09
  const from=gate-Math.floor((gate-a-.2)/3)*3,count=Math.floor((z-.2-from)/3),to=from+count*3
  panels(a,from,left,right);panels(to,z,left,right)
  const shade=(k:number)=>color.clone().multiplyScalar(k)
  const [flat,lit,dim]=[shade(1.6),shade(1.9),shade(1.35)]
  // Where the layout is mirrored the corners run the other way round.
  const down=b.course.layoutSign(gate)>0
  const face=(p:T.Vector3,q:T.Vector3,r:T.Vector3,s:T.Vector3,c:T.Color)=>down?b.quad('base',p,q,r,s,c):b.quad('base',s,r,q,p,c)
  for(let i=0;i<count;i++)for(let k=0;k<n;k++){
    const u=from+i*3,v=u+3,l=left+k*wide,r=l+wide,q=wide*.3
    const at=(d:number,x:number,h:number)=>b.coord(d,x,top+h)
    const ring=[[u,l],[u,r],[v,r],[v,l]] as const,foot=[[u+ridge,l+ridge],[u+ridge,r-ridge],[v-ridge,r-ridge],[v-ridge,l+ridge]] as const
    const head=[[u+.95,l+q],[u+.95,r-q],[v-.95,r-q],[v-.95,l+q]] as const
    for(let j=0;j<4;j++){
      const m=(j+1)%4
      face(at(...ring[m],0),at(...ring[j],0),at(...foot[j],0),at(...foot[m],0),flat)
      face(at(...foot[m],0),at(...foot[j],0),at(...head[j],cofferRise),at(...head[m],cofferRise),j%2?dim:lit)
    }
    face(at(...head[3],cofferRise),at(...head[2],cofferRise),at(...head[1],cofferRise),at(...head[0],cofferRise),flat)
    if((i+k)%2===0)airOutlet(b,'square',u+1.5,(l+r)/2,top+cofferRise)
  }
}
