import {Batch,HALF,PI} from '../geometry.ts'
import {railFoot,railPierSite} from '../rail-ground.ts'
import {gateBoard,letters,pave,street} from './forecourt.ts'
import type {signs} from '../signs.ts'
import type {Platform} from '../../course.ts'

// Street fronts of three stations below the Suin viaduct. Arrangement and
// colours follow photographs of each front. Sources are in
// docs/seoul-suin-platforms.md. Sizes are estimated from doors and people.
type Labels=ReturnType<typeof signs>

/** Soraepogu. The middle bows out over the street: glazing between teal
 * columns, a teal canopy, a white band with the name and a tall teal window. */
export function soraeFront(b:Batch,st:Platform,labels:Labels,x:number,s:number,half:number,eave:number){
  const g=street(b,st.d,x+s*4),low=g+4.4,high=g+5.45,band=Math.max(high+.9,-.3),head=2.55
  const foot=railFoot(b.course,st.d,x+s*2,-8,4,2*half),d=(u:number)=>st.d+u
  const bow=(u:number)=>1.05+3.4*(1-(u/half)**2)
  const n=18,cut=(i:number)=>-half+2*half*i/n
  const teal=0x6da7a3,tile=0xe2dfd6,joint=0xa9a69d,metal=0xcdd6d4
  const p=(u:number,y:number,o=0)=>b.coord(d(u),x+s*(bow(u)+o),y)
  for(let i=0;i<n;i++){
    const u=cut(i),v=cut(i+1),m=(u+v)/2,door=Math.abs(m)<17.5
    const wall=(key:string,y:number,h:number,o:number,color:number)=>b.quad(key,p(u,y,o),p(v,y,o),p(v,h,o),p(u,h,o),color,1.6)
    if(door){
      wall('base',foot,band,-1.9,0x2f3a39)
      wall('glass',g,low,-1.3,0x6d9490)
      wall('glass',high,band,-1.3,0x5d8f8a)
      for(let k=0;k<3;k++){const q=u+(v-u)*k/3;b.box('steel',d(q),x+s*(bow(q)-1.24),(g+band)/2,.1,band-g,.07,metal)}
      for(const y of [g+2.5,g+3.4])b.rod('steel',p(u,y,-1.24),p(v,y,-1.24),.04,metal)
      b.quad('base',p(u,band,-1.9),p(v,band,-1.9),p(v,band),p(u,band),0xc9c6bd,1.6)
    }else{
      wall('base',foot,g+2.6,0,0xc6a680)
      wall('base',g+2.6,band,0,tile)
    }
    wall('base',band,head,.02,tile)
    for(let y=band+.9;y<head-.2;y+=.9)b.rod('steel',p(u,y,.025),p(v,y,.025),.012,joint)
    for(const k of [0,.5])b.box('steel',d(u+(v-u)*k),x+s*(bow(u+(v-u)*k)+.02),(band+head)/2,.014,head-band,.025,joint)
    // Teal canopy, a little longer than the glazing.
    if(Math.abs(m)<22){
      wall('paint',low,high,2,teal)
      b.quad('paint',p(u,high),p(v,high),p(v,high,2),p(u,high,2),teal)
      b.quad('base',p(u,low,-1.3),p(v,low,-1.3),p(v,low,2),p(u,low,2),0x7fa5a1,1.6)
    }
    // Tall windows above the name, up to the edge of the roof.
    wall('base',head,head+.6,-.02,0x7fb7ae)
    wall('glass',head+.6,eave,-.04,0x7fb3b2)
    for(const y of [head+.6,(head+eave)/2+.3,eave-.05])b.rod('paint',p(u,y),p(v,y),.045,metal)
    for(const k of [0,.5])b.box('paint',d(u+(v-u)*k),x+s*bow(u+(v-u)*k),(head+eave)/2,.12,eave-head,.08,metal)
    const r=(q:number,o:number,y:number)=>b.coord(d(q),x+s*o,y)
    b.quad('base',r(u,.4,eave+.36),r(v,.4,eave+.36),r(v,bow(v)+.9,eave+.2),r(u,bow(u)+.9,eave+.2),0x8f9294,1.6)
    b.quad('base',r(u,.4,eave),r(v,.4,eave),r(v,bow(v)+.9,eave-.04),r(u,bow(u)+.9,eave-.04),0x9b8f86,1.6)
    b.quad('paint',p(u,eave-.04,.9),p(v,eave-.04,.9),p(v,eave+.2,.9),p(u,eave+.2,.9),0x6c6f70)
  }
  for(const o of [-1,1])b.box('base',d(o*half),x+s*bow(half)/2,(foot+eave)/2,bow(half),eave-foot,.2,tile)
  for(const u of [-12.9,-4.3,4.3,12.9])b.pole('base',d(u),x+s*(bow(u)-.6),(foot+band)/2,.62,band-foot,teal)
  gateBoard(b,labels.entrance,st.d,x+s*(bow(0)+2.1),(low+high)/2,7.6,s)
  letters(b,labels.exterior,st.d,x+s*(bow(0)+.18),(band+head)/2,1.75,s)
  pave(b,st.d-half,st.d+half,x+s*.6,x+s*22,'brick')
}

/** Wolgot. Pale blue square piers stand in front of dark glazing, one below
 * each mast, with a blue canopy over the doors. */
export function wolgotFront(b:Batch,st:Platform,labels:Labels,x:number,s:number,a:number,z:number,pitch:number,top:number){
  const n=Math.round((z-a)/pitch),blue=0x9dbfc9,rail=0xb9bfae
  const foot=railFoot(b.course,(a+z)/2,x,-6,2,z-a),g=street(b,st.d,x+s*2)
  b.box('base',(a+z)/2,x-s*2.3,(foot+top)/2,.1,top-foot,z-a,0x2b3334)
  b.box('glass',(a+z)/2,x-s*1.9,(g+top-1.3)/2,.06,top-1.3-g,z-a,0x4c7a7c)
  for(let k=0;k<5;k++)b.box('steel',(a+z)/2,x-s*1.8,top-1.15+k*.24,.1,.07,z-a,rail)
  for(let i=0;i<=n;i++){
    const d=a+(z-a)*i/n
    b.box('base',d,x-s*.7,(foot+top)/2,1.5,top-foot,1.6,blue)
    for(let y=g+1.1;y<top-.2;y+=1.1)b.box('steel',d,x-s*.7,y,1.51,.025,1.61,0x7f9ea8)
    if(i<n)for(const k of [.28,.5,.72])b.box('steel',d+(z-a)/n*k,x-s*1.84,(g+top-1.3)/2,.1,top-1.3-g,.08,0xcfd2d0)
  }
  b.box('base',(a+z)/2,x-s*1.1,top+.02,2.3,.06,z-a,0xb8b9b2)
  const long=4*pitch+1.6
  b.box('paint',st.d,x+s*.5,top+.42,1.1,.95,long,0x4a69ae)
  for(const y of [top+.2,top+.64])b.box('paint',st.d,x+s*1.055,y,.012,.03,long,0x34508c)
  gateBoard(b,labels.entrance,st.d,x+s*1.13,top+.42,6.8,s)
  letters(b,labels.exterior,st.d,x+s*.55,2.55,1.5,s)
  pave(b,a,z,x-s*1.8,x+s*20,'slab')
}

/** Incheon Nonhyeon. The hall hangs between the tracks and the street on
 * piers. A white landing block outside it has a covered flight on each side. */
export function nonhyeonFront(b:Batch,st:Platform,labels:Labels,x:number,s:number,hall:number){
  const white=0xe3e2de,joint=0xaeada7,green=0x5d7f72,frame=0x6c7472,pane=0x6f8f8d
  const mid=x+s*3.1,out=mid+s*2.2,inn=mid-s*1.95,half=4.4,floor=hall+.75,roof=Math.min(floor+4.4,.6)
  const g=street(b,st.d,mid)
  if(floor-g<1.5)return
  // Landing block with a strip of windows under its flat roof.
  b.box('base',st.d,(x+out)/2,hall+.3,Math.abs(out-x),.6,2*half,0xb9b7af)
  b.box('base',st.d,out,(hall+floor+2)/2,.24,floor+2-hall,2*half,white)
  b.box('glass',st.d,out,floor+2.6,.1,1.2,2*half,pane)
  b.box('base',st.d,out,(floor+3.2+roof)/2,.24,roof-floor-3.2,2*half,white)
  b.box('base',st.d,(x+out)/2+s*.15,roof+.14,Math.abs(out-x)+.5,.28,2*half+.5,0xd0d0cb)
  for(let i=0;i<=6;i++)b.box('paint',st.d-half+2*half*i/6,out+s*.06,floor+2.6,.08,1.2,.08,frame)
  for(const y of [hall+1,floor+1.1,roof-.6])b.box('steel',st.d,out+s*.124,y,.01,.025,2*half,joint)
  for(const o of [-1,1]){
    b.box('base',st.d+o*half,(x+inn)/2,(hall+roof)/2,Math.abs(inn-x),roof-hall,.24,white)
    b.box('base',st.d+o*half,mid,(floor+2.7+roof)/2,3.9,roof-floor-2.7,.24,white)
    b.box('column',st.d+o*(half-1),out-s*.7,(railFoot(b.course,st.d,out,-6,2,8)+hall)/2,.9,hall-railFoot(b.course,st.d,out,-6,2,8),.9,0xb7b3a8)
    const e=st.d+o*half,rise=.17,run=.3,foot=street(b,e+o*(floor-g)/rise*run,mid),n=Math.ceil((floor-foot)/rise),h=(floor-foot)/n
    const end=e+o*n*run,at=(t:number,q:number,y:number)=>b.coord(e+o*t*n*run,q,floor-(floor-foot)*t+y)
    // Fixed steps beside a moving stair.
    for(let i=0;i<n;i++)for(const [q,w,c] of [[.85,1.9,0xa3a19a],[-1.05,1.2,0x35393b]] as const)
      b.box('granite',e+o*(i+.5)*run,mid+s*q,floor-(i+1)*h+h/2-.12,w,h+.24,run,c)
    for(const q of [-1.72,-.4,-.12,1.78])b.rod('steel',at(0,mid+s*q,.95),at(1,mid+s*q,.95),.035,q<-.1&&q>-1.8?0x24282a:0xb9bdbd)
    for(const q of [inn,out]){
      const slab=(key:string,u:number,v:number,k:number,color:number)=>b.quad(key,at(0,q+k,u),at(1,q+k,u),at(1,q+k,v),at(0,q+k,v),color,1.6)
      slab('base',-.7,1.05,0,white);slab('glass',1.05,2.65,0,pane);slab('base',2.65,3.5,0,white)
      for(const y of [.2,3.05])b.rod('steel',at(0,q+s*.01,y),at(1,q+s*.01,y),.013,joint)
      const m=Math.round(n*run/1.6)
      for(let i=0;i<=m;i++){
        const t=i/m,y=floor-(floor-foot)*t
        b.box('paint',e+o*t*n*run,q,y+1.85,.12,1.7,.1,frame)
        b.box('steel',e+o*t*n*run,q+(q===out?s:-s)*.006,y+.2,.01,1.7,.025,joint)
      }
    }
    b.quad('base',at(0,inn,3.5),at(1,inn,3.5),at(1,out,3.5),at(0,out,3.5),0xc9cac6,1.6)
    b.quad('base',at(0,inn,2.65),at(1,inn,2.65),at(1,out,2.65),at(0,out,2.65),0xd4d3cd,1.6)
    b.quad('base',at(0,inn,-.7),at(1,inn,-.7),at(1,out,-.7),at(0,out,-.7),0xaaa89f,1.6)
    // Flat porch on green piers at the street.
    for(const q of [inn,out])b.box('base',end+o*2.1,q,foot+1.3,.6,2.9,.8,green)
    b.box('base',end+o*1.1,mid,foot+3.3,Math.abs(out-inn)+.9,1.25,3,white)
    b.box('steel',end+o*2.606,mid,foot+3.3,Math.abs(out-inn)+.9,.025,.01,joint)
    if(labels.entrance){
      b.box('paint',end+o*2.63,mid,foot+3.35,3.8,.56,.06,0x1d57a8)
      b.face(labels.entrance,end+o*2.67,mid,foot+3.35,3.68,.46,o>0?PI:0)
    }
    b.box('granite',end+o*1.6,mid,foot-.12,4.3,.28,3.4,0xaaa8a1)
  }
}

/** Piers beneath a hall between u and v, moved clear of the carriageways. */
export function hallPiers(b:Batch,u:number,v:number,l:number,r:number,soffit:number,color=0xb3ab9a){
  const n=Math.max(2,Math.round((v-u)/11)),rows=Math.max(2,Math.round((r-l)/10))
  b.sweep('cement',u,v,[[l,soffit],[r,soffit]],0x9d9a92,2.4,5)
  for(let i=0;i<n;i++)for(let j=0;j<rows;j++){
    const q=l+1.4+(r-l-2.8)*j/(rows-1),site=railPierSite(b.course,u+(v-u)*(i+.5)/n,()=>q)
    if(!site||site.d<u+1||site.d>v-1)continue
    const x=q+site.posts[0]
    if(x<l+.9||x>r-.9)continue
    const foot=railFoot(b.course,site.d,x,-16,1.5,1.5)
    b.box('column',site.d,x,(foot+soffit)/2,1.3,soffit-foot,1.3,color)
  }
}

/** One fabric funnel of the Wolgot roof with its mast and wall bracket. */
export function funnel(b:Batch,d:number,wall:number,s:number,edge:number,eave:number,pitch:number,sill:number){
  const tip=sill+1.6,rows=4,cols=8,fabric=0xf1efe9
  const p=(i:number,j:number)=>{
    const t=i/rows,u=2*j/cols-1,w=t**1.35
    // The cloth is stretched to an arched edge between neighbouring masts.
    return b.coord(d+u*pitch/2*(.03+.97*w),wall+s*(.42+(edge+.9)*w*Math.cos(u*HALF)),tip+(eave+.9-tip)*t)
  }
  for(let i=0;i<rows;i++)for(let j=0;j<cols;j++){
    b.quad('base',p(i,j),p(i,j+1),p(i+1,j+1),p(i+1,j),fabric)
    b.quad('base',p(i+1,j),p(i+1,j+1),p(i,j+1),p(i,j),0xe4e2da)
  }
  const x=wall+s*.42
  b.pole('paint',d,x,(sill-.2+eave+4.3)/2,.085,eave+4.5-sill,0xe6e6e2)
  for(const o of [-1,1])b.rod('paint',b.coord(d,x,eave+4.2),b.coord(d+o*pitch*.42,wall-s*.3,eave+.5),.022,0xc9cbca)
  b.rod('paint',b.coord(d,x,eave+4.2),b.coord(d,wall-s*3.4,eave+1.9),.022,0xc9cbca)
  // Pointed grey bracket on the parapet.
  const q=(u:number,o:number,y:number)=>b.coord(d+u,wall+s*o,y),c=0x9d9d98
  const m=q(0,.75,sill-.35),n=q(0,.08,sill-1.75)
  b.quad('base',q(-.85,.08,sill-.1),m,n,n,c);b.quad('base',m,q(.85,.08,sill-.1),n,n,c)
  b.quad('base',n,n,m,q(-.85,.08,sill-.1),c);b.quad('base',n,n,q(.85,.08,sill-.1),m,c)
  b.quad('base',q(-.85,.08,sill-.1),q(0,.08,sill+.15),q(.85,.08,sill-.1),m,0xb1b1ac)
  b.quad('base',m,q(.85,.08,sill-.1),q(0,.08,sill+.15),q(-.85,.08,sill-.1),0xb1b1ac)
}
