import type {Vector3} from 'three'
import type {signs} from '../signs.ts'

export type Labels=ReturnType<typeof signs>
// Local metres: u along the track, v from the footprint's centre away from
// the track, y above the forecourt.
export type Site={
  at:(u:number,v:number,y:number)=>Vector3
  box:(key:string,u:number,v:number,y:number,along:number,deep:number,high:number,color:number)=>void
  quad:(color:number,...p:[number,number,number][])=>void
  rod:(p:[number,number,number],q:[number,number,number],r:number,color:number)=>void
  // `back` turns the lettering towards the tracks.
  sign:(key:string,u:number,v:number,y:number,w:number,h:number,back?:boolean)=>void
}
// A tiled hip-and-gable roof with lifted corners, its ridge along `axis`.
export function tiled(s:Site,cu:number,cv:number,a:number,b:number,eave:number,ridge:number,axis:'u'|'v',
  gable=0xd9a04a,rafter:[number,number]=[0x8f5c1d,0xd8962e]){
  const hip=.44,rows=5
  const put=(x:number,y:number,h:number):[number,number,number]=>axis==='u'?[cu+x,cv+y,h]:[cu+y,cv+x,h]
  const rise=(t:number)=>eave+(ridge-eave)*(.6*t+.4*t*t)
  const lift=(k:number,t:number)=>.62*Math.abs(k)**5*(1-t)**2
  const reach=(t:number)=>a-b*Math.min(t,hip)
  const tiles=(columns:number,steps:number[],place:(k:number,t:number)=>[number,number,number])=>{
    for(let i=0;i<columns;i++)for(let j=1;j<steps.length;j++){
      const p=2*i/columns-1,q=2*(i+1)/columns-1,t=steps[j-1],v=steps[j]
      s.quad(i%2?0x3d4045:0x565a60,place(p,t),place(q,t),place(q,v),place(p,v))
    }
  }
  const slope=[...Array(rows+1).keys()].map(j=>j/rows),low=[0,hip/2,hip]
  const long=2*Math.round(2*a/.8/2)+1,short=2*Math.round(2*b/.8/2)+1
  for(const o of [-1,1]){
    tiles(long,slope,(k,t)=>put(k*reach(t),o*b*(1-t),rise(t)+lift(k,t)))
    tiles(short,low,(k,t)=>put(o*reach(t),k*b*(1-t),rise(t)+lift(k,t)))
    // Pediment, with its barge boards.
    const x=o*(reach(hip)-.45),w=b*(1-hip)
    s.quad(gable,put(x,-w,rise(hip)-.1),put(x,w,rise(hip)-.1),put(x,0,ridge-.12))
    for(const k of [-1,1]){
      s.rod(put(o*reach(hip),k*w,rise(hip)+.08),put(o*reach(hip),0,ridge+.08),.17,0x4a4d52)
      s.rod(put(o*reach(hip),k*w,rise(hip)+.08),put(o*reach(hip/2),k*b*(1-hip/2),rise(hip/2)+lift(1,hip/2)+.08),.15,0x4a4d52)
      s.rod(put(o*reach(hip/2),k*b*(1-hip/2),rise(hip/2)+lift(1,hip/2)+.08),put(o*a,k*b,eave+.7),.15,0x4a4d52)
      s.rod(put(o*a,k*b,eave+.7),put(o*(a+.02),k*(b+.02),eave+.95),.16,0xdedcd4)
    }
    // Rafters under the eaves.
    const inner=1.45
    const under=(columns:number,place:(k:number,near:boolean)=>[number,number,number])=>{
      for(let i=0;i<columns;i++){
        const p=2*i/columns-1,q=2*(i+1)/columns-1
        s.quad(rafter[i%2],place(p,false),place(q,false),place(q,true),place(p,true))
      }
    }
    under(long,(k,near)=>near?put(k*(a-inner),o*(b-inner),eave-.42):put(k*a,o*b,eave-.06+lift(k,0)))
    under(short,(k,near)=>near?put(o*(a-inner),k*(b-inner),eave-.42):put(o*a,k*b,eave-.06+lift(k,0)))
  }
  s.rod(put(-reach(1),0,ridge+.14),put(reach(1),0,ridge+.14),.24,0x4a4d52)
}
export const white=0xecece8,pale=0xdcdfdf,slate=0x8fa3a8
// Panel joints on a wall facing away from the tracks.
export function joints(s:Site,u:number,v:number,along:number,lo:number,hi:number,pitch:number){
  for(let y=lo+pitch;y<hi-.2;y+=pitch)s.box('base',u,v,y,along,.03,.035,0xa9adad)
}
/** Glazed front with white mullions, as an opaque reflective tint. */
export function glazed(s:Site,u:number,v:number,along:number,lo:number,hi:number,pitch:number,tint=slate){
  s.box('paint',u,v,(lo+hi)/2,along,.12,hi-lo,tint)
  const n=Math.max(1,Math.round(along/pitch))
  for(let i=0;i<=n;i++)s.box('steel',u-along/2+along*i/n,v+.08,(lo+hi)/2,.09,.12,hi-lo,0xe3e8e8)
  const rows=Math.max(1,Math.round((hi-lo)/1.6))
  for(let i=0;i<=rows;i++)s.box('steel',u,v+.08,lo+(hi-lo)*i/rows,along,.1,.08,0xe3e8e8)
}

