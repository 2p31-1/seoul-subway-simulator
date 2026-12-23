import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'

// Structures over the tracks of the Gyeongchun Line, read off cab views of a
// Seoul-bound train (docs/seoul-station-survey.md). The bay they stand in
// comes from the stairs, and lengths and heights are estimates made against
// the screen doors.
const built=['K119','K121','P129','P132','P135']
export const hasCrossing=(line:string,code:string)=>
  built.includes(code)&&(line.startsWith('Kf')||line==='Kc'&&code[0]==='K')

export function stationCrossing(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number,hall:number,access:number,f:number){
  const code=st.stop.code,mid=(lo+hi)/2,span=hi-lo
  // Beside the train, sides swap with the direction of travel.
  const east=b.course.dir<0?1:-1
  // Distances grow along the course, so Seoul lies behind an outbound train.
  const seoul=-b.course.dir
  const pane=(d:number,x:number,y:number,w:number,h:number,color:number)=>b.box('glass',d,x,y,w,h,.08,color)
  if(code==='K119'){
    // Jungnang: a glazed vault over all four tracks, crossed by a gallery,
    // with a wheel window in either side wall.
    const from=access+seoul*5.95,to=access-seoul*5.95,deck=from-seoul*3.9
    const arch=[-5.95,-5.25,-3.35,0,3.35,5.25,5.95].map((q,i)=>[access+q,[8.62,10.7,12.2,12.75][3-Math.abs(i-3)]])
    b.box('cement',from-seoul*1.95,mid,8.02,span,1.15,3.9,0x9b968c)
    for(const y of [7.4,8.66])b.box('paint',deck-seoul*.05,mid,y,span,.16,.2,0xd3d7d0)
    const n=Math.round(span/3.1)
    for(let j=1;j<arch.length;j++){
      const [d,y]=arch[j-1],[e,h]=arch[j]
      for(const [l,r] of [[lo,hi],[hi,lo]])
        b.quad('dangsan-skylight',b.coord(d,l,y),b.coord(d,r,y),b.coord(e,r,h),b.coord(e,l,h),0x9fdcd6)
      for(let i=0;i<=n;i++){
        const x=lo+span*i/n
        b.rod('paint',b.coord(d,x,y-.04),b.coord(e,x,h-.04),.05,0xcfd8d2,.1)
      }
      b.rod('paint',b.coord(d,lo,y),b.coord(d,hi,y),.05,0xcfd8d2,.08)
    }
    for(const d of [from,to])b.rod('paint',b.coord(d,lo,8.62),b.coord(d,hi,8.62),.09,0xcfd8d2,.18)
    for(const x of [lo,hi]){
      const s=x===lo?1:-1,o=x+s*.12,y=8.5,r=2.75
      b.box('base',access,x,5.6,.2,.5,11.9,0xd8d2bb)
      // Wall round the wheel, cut into sixteen steps.
      const rim=(t:number,q:number)=>b.coord(access+q*Math.cos(t),x,y+q*Math.sin(t))
      const edge=(t:number)=>{
        const c=Math.abs(Math.cos(t)),v=Math.sin(t),k=Math.min(5.95/(c+1e-6),(v>0?2.4+1.75*(1-c*c):2.9)/(Math.abs(v)+1e-6))
        return Math.max(r,k)
      }
      for(let i=0;i<16;i++){
        const t=i*Math.PI/8,u=t+Math.PI/8
        const q=[rim(t,r),rim(u,r),rim(u,edge(u)),rim(t,edge(t))]
        b.quad('base',q[0],q[1],q[2],q[3],0xd8d2bb,2);b.quad('base',q[3],q[2],q[1],q[0],0xd8d2bb,2)
        const g=[rim(t,0),rim(t,r),rim(u,r),rim(u,0)]
        b.quad('dangsan-skylight',g[0],g[1],g[2],g[3],0xb4e6e0);b.quad('dangsan-skylight',g[3],g[2],g[1],g[0],0xb4e6e0)
        const p=(w:number,q:number)=>b.coord(access+q*Math.cos(w),o,y+q*Math.sin(w))
        b.rod('paint',p(t,r),p(u,r),.12,0xe4e6df,.2)
        b.rod('paint',p(t,1.05),p(u,1.05),.05,0xe4e6df,.1)
        if(i%2===0)b.rod('paint',p(t,1.05),p(t,r),.05,0xe4e6df,.1)
      }
    }
    return
  }
  if(code==='K121'){
    // Mangu: two rows of windows in a white hall, against a taller block.
    b.box('cement',hall,mid,7.42,span+2,.5,14.2,0x57564f)
    b.box('base',hall,mid,10.75,span+2,6.2,13.7,0xe3e4e0)
    b.box('base',hall,mid,14.05,span+3,.34,15,0xeceeea)
    for(const s of [-1,1]){
      const d=hall+s*6.87,n=Math.round(span/2.7)
      for(const [y,h] of [[9.45,1.05],[12.1,1.85]]){
        pane(d+s*.06,mid,y,span-.6,h,0x3f747c)
        b.box('steel',d+s*.11,mid,y+h*.16,span-.6,.06,.08,0xc9d2d2)
        for(let i=0;i<=n;i++)b.box('base',d+s*.02,lo+.3+(span-.6)*i/n,y,.34,h+.04,.3,0xe3e4e0)
      }
      for(const x of [lo-.5,hi+.5])b.box('cement',hall+s*5.6,x,3.6,.6,7.2,.8,0xb9b8b2)
    }
    const x=(east>0?hi:lo)+east*2.6
    b.box('base',hall+seoul*2.5,x,12.6,5.4,10.8,19,0xe6e7e3)
    for(const s of [-1,1])for(const y of [10.4,14.6])b.box('glass',hall+seoul*2.5+s*9.52,x-east*1.1,y,.9,1.3,.08,0x46585f)
    return
  }
  if(code==='P129'){
    // Cheonmasan: a teal passage between white eaves.
    b.box('cement',hall,mid,6.95,span+3,.8,9.4,0x8e8f8c)
    b.box('base',hall,mid,8.95,span+3,3.2,8.6,0x3f9698)
    b.box('base',hall,mid,10.72,span+3.4,.34,11.4,0xe9ebe8)
    b.box('base',hall,mid,7.5,span+3.2,.3,9.8,0xe9ebe8)
    const n=Math.round(span/3.2)
    for(const s of [-1,1]){
      const d=hall+s*4.33
      for(let i=0;i<n;i++){
        const x=lo+span*(i+.5)/n
        b.box('paint',d,x,9.25,1.3,1.3,.06,0xf0f2f0)
        b.box('glass',d+s*.03,x,9.25,1.08,1.08,.06,0x7fb4ba)
        b.box('paint',d+s*.06,x,9.25,.08,1.1,.04,0xf0f2f0)
      }
      for(const x of [lo-.5,hi+.5])b.box('cement',hall+s*3.6,x,3.4,.6,6.8,.7,0xb9b8b2)
    }
    return
  }
  if(code==='P132'){
    // Cheongpyeong: a ribbed roof over both platforms in the middle of the
    // station. Its ribs run on past the eaves, rising to the station side.
    const from=st.d-24,to=st.d+24,l=lo-1.4,r=hi+1.4,low=8.5,high=9.7
    const y=(x:number)=>low+(high-low)*(east>0?(x-l)/(r-l):(r-x)/(r-l))
    b.sweep('roof-deck',from,to,[[r,y(r)],[l,y(l)]],0xb9a387,.9,8,undefined,()=>2.2)
    b.sweep('base',from,to,[[l,y(l)+.12],[r,y(r)+.12]],0xc9ccc8,2,8)
    for(const x of [l,r])b.sweep('paint',from,to,[[x,y(x)-.3],[x,y(x)+.3]],0xd3d2cb,1,8),b.sweep('paint',from,to,[[x,y(x)+.3],[x,y(x)-.3]],0xd3d2cb,1,8)
    for(let i=0;i<=16;i++){
      const d=from+(to-from)*i/16
      b.rod('paint',b.coord(d,l-2.2,y(l-2.2)-.2),b.coord(d,r+2.2,y(r+2.2)-.2),.1,0xcfc5b2,.16)
    }
    for(let i=0;i<=4;i++){
      const d=from+(to-from)*i/4
      b.rod('paint',b.coord(d,l,y(l)-.55),b.coord(d,r,y(r)-.55),.2,0xc4ab8a)
      for(const x of [lo-.5,hi+.5])b.pole('paint',d,x,(f+y(x)-.5)/2,.16,y(x)-.5-f,0xcfcdc5)
    }
    return
  }
  // Gulbongsan: the Seoul end of both platforms runs into a panelled hall
  // that stops short of the tunnel.
  const near=b.course.dir>0?a-1:z-23,c=near+12
  for(const x of [lo-.5,hi+.5]){
    const s=x<mid?1:-1
    b.box('base',c,x,3.9,.4,10.2,24,0xb7babb)
    for(const y of [2.6,4.4,6.2])b.box('paint',c,x+s*.21,y,.02,.05,23.8,0x8d9193)
    for(let i=0;i<6;i++)b.box('glass',near+2.5+i*3.8,x+s*.21,3.4,.06,1.1,1.5,0xcfe0e4)
  }
  b.box('base',c,mid,8.9,span+2,.7,24.6,0xc9ccca)
  b.sweep('base',near,near+24,[[hi+.4,8.52],[lo-.4,8.52]],0xa3a7a8,2,8,undefined,()=>1.6)
  for(const d of [near,near+24])b.box('base',d,mid,8.35,span+1.6,.9,.5,0xd6d8d5)
  b.box('light',c,mid+east*1.4,8.4,.3,.06,20,0xffffff)
}
