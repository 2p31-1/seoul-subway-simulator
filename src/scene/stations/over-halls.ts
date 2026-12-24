import {Color} from 'three'
import type {Batch} from '../geometry.ts'
import type {Course,Platform} from '../../course.ts'
import {railFoot} from '../rail-ground.ts'
import {gapAt,sidingAt} from '../way.ts'

// Cladding of the ticket halls carried over the tracks, from street and
// platform photographs in docs/seoul-station-survey.md. The size of the span
// stays with the common bridge.
export type HallLook={wall:number,glass:number,trim:number,frame?:number,vault?:number,gable?:number}
const looks:Record<string,HallLook>={
  K335:{wall:0xe6e8e6,glass:0x31485a,trim:0xf1f2f0},
  K330:{wall:0xc9cccb,glass:0x7f9ca2,trim:0xdfe1df},
  K329:{wall:0xe3e7e7,glass:0x3d9680,trim:0xeef0ef,vault:0xd3dadb},
  K328:{wall:0xe4e7e6,glass:0x23877b,trim:0xeceeed,frame:0x7fb3aa},
  K327:{wall:0xa2a6a7,glass:0x3f8079,trim:0xc6c9c9},
  K326:{wall:0xd9dcdb,glass:0x8fb6c0,trim:0xe9ebea},
  K325:{wall:0x978d80,glass:0x86bcbd,trim:0x8b8175,frame:0xe3e8e6},
  K324:{wall:0xe4e6e3,glass:0x35897c,trim:0xf0f1ef},
  K323:{wall:0xd8d2c2,glass:0x7d9f74,trim:0xe3dece,frame:0xb09a55},
  K321:{wall:0xc4c8cc,glass:0x5d7f92,trim:0xdadddf},
  K317:{wall:0xd6cfc6,glass:0x5c9486,trim:0xe3ddd4,vault:0x8fc3cc},
  K122:{wall:0xdcdcd3,glass:0x4c6f72,trim:0xe6e6de,gable:0x8d7c6d},
  K124:{wall:0xd9d4c4,glass:0x47777f,trim:0xe6e2d6},
  K126:{wall:0xb9bdbb,glass:0x2f7268,trim:0xd3d6d4},
  // Surisan, exits 1 and 3 (44222, 44229, 44241): white panels and green glass.
  '445':{wall:0xdfe0db,glass:0x4f8276,trim:0xe6e7e3,frame:0x6f9f92}
}
export const hallLook=(c:Course,st:Platform):HallLook|undefined=>/^K[c4]S?$/.test(c.line.code)?looks[st.stop.code]:undefined

/** Barrel roof laid across the tracks, over the flat top of the bridge. */
export function hallVault(b:Batch,d:number,x:number,span:number,color:number){
  const n=10,half=7.5,rise=3.6,y=(t:number)=>12.1+rise*(1-t*t)
  for(let i=0;i<n;i++){
    const p=2*i/n-1,q=2*(i+1)/n-1,l=x-span/2,r=x+span/2
    const at=(t:number,u:number,o=0)=>b.coord(d+half*t,u,y(t)+o)
    b.quad('base',at(p,l),at(p,r),at(q,r),at(q,l),color,2)
    b.quad('base',at(q,l),at(q,r),at(p,r),at(p,l),color,2)
    // Glazed gables towards the streets.
    for(const u of [l+.3,r-.3]){
      const f=(t:number)=>b.coord(d+half*t,u,12)
      b.quad('glass',f(p),f(q),at(q,u),at(p,u),0x5fa596)
      b.quad('glass',at(p,u),at(q,u),f(q),f(p),0x5fa596)
    }
  }
}

/** Yangwon: a glazed gable above the tracks at both ends of the hall. */
export function hallGable(b:Batch,d:number,x:number,look:HallLook&{gable:number},half=7.4){
  const wide=8.2,inner=6,foot=12.1,top=17.5,peak=top-1.2,glass=look.glass,bar=0xc3cac7
  const p=(e:number,u:number,y:number)=>b.coord(d+e,x+u,y)
  const both=(key:string,q:ReturnType<typeof p>[],c:number)=>{
    b.quad(key,q[0],q[1],q[2],q[3],c,2);b.quad(key,q[3],q[2],q[1],q[0],c,2)
  }
  for(const k of [-1,1]){
    both('base',[p(-half,0,top),p(-half,k*wide,foot),p(half,k*wide,foot),p(half,0,top)],look.gable)
    for(const s of [-1,1]){
      const e=s*(half+.12),g=s*(half-.05)
      both('base',[p(e,0,top),p(e,0,peak),p(e,k*inner,foot),p(e,k*wide,foot)],look.gable)
      both('paint',[p(g,0,peak),p(g,0,foot),p(g,k*inner/2,foot),p(g,k*inner/2,(peak+foot)/2)],glass)
      both('paint',[p(g,k*inner/2,(peak+foot)/2),p(g,k*inner/2,foot),p(g,k*inner,foot),p(g,k*inner,foot)],glass)
      // Small paired windows either side of the glass.
      for(const u of [5,8.2])b.box('paint',d+s*(half-.45),x+k*u,9.3,2.1,1.1,.12,glass)
    }
  }
  for(const s of [-1,1]){
    // The glass narrows in steps down the wall.
    for(let i=0;i<4;i++)b.box('paint',d+s*(half-.22),x,foot-(i+.5)*.8,2*(inner-i*1.35),.8,.64,glass)
    for(let i=0;i<9;i++){
      const y=foot-3.2+i*.8,w=y<foot?inner-(foot-y)/.8*1.35+1.35:inner*(peak-y)/(peak-foot)
      if(w>.3)b.box('paint',d+s*(half+.12),x,y,2*Math.min(w,inner),.07,.06,bar)
    }
    for(let i=-4;i<=4;i++){
      const u=i*1.35,hi=foot+(peak-foot)*(1-Math.abs(u)/inner),lo=foot-.8*Math.min(4,Math.floor((inner-Math.abs(u))/1.35)+1)
      b.box('paint',d+s*(half+.12),x+u,(lo+hi)/2,.07,hi-lo,.06,bar)
    }
  }
}

// Street buildings on either side of the tracks which carry those halls.
// Limits come from the OpenStreetMap footprints in seoul-buildings.bin, which
// the town leaves out because they lie across the rails: distance along the
// line towards Jipyeong, then across it from the outbound road. Roof heights
// above the rail are counted in storeys on the photographs. `front` is the side
// (outbound road left -1, right 1) where a front from houses.ts stands
// against the wing. Wings stop short of those fronts.
type Wing=[from:number,to:number,left:number,right:number,top:number,front?:number]
const wings:Record<string,Wing>={
  K335:[-144,-87,-20,47,14.5,1],K330:[-57,21,-15,24,11.6],K328:[-64,18,-51,15,12.4],K327:[-35,7,-14,29,12.6],
  K326:[-61,-13,-30,42.4,14,1],K325:[-43,39,-38,13,10.8],K324:[-136,-41,-24,18,12.6],K323:[-11,19,-29,22,12,1],
  K321:[-23,58,-38,43,14.6,-1],K320:[-47,15,-9,39,11.8],K319:[48,121,-43,39,11],K317:[-87,29,-41,11,11.6,-1],
  K122:[-55,29,-18,26,11.4],K124:[-33,29,-38,36,12.2],K126:[-40,30,-39,32,13.6],K135:[-75,9,-12,68,13],
  K136:[22,77,-8,40,9.6],
  // Trains for Seoul Station keep to another pair of tracks here.
  'KcS K320':[-46,16,-21.8,26.2,11.8],'KcS K319':[47,120,-56.2,25.8,11],'KcS K317':[-67,49,-13.5,38.5,11.6,-1]
}
const plain:HallLook={wall:0xd3d6d5,glass:0x6d8b93,trim:0xe3e5e3}
export function hallWings(b:Batch,st:Platform,lo:number,hi:number){
  const c=b.course,row=/^KcS?$/.test(c.line.code)?wings[c.line.code+' '+st.stop.code]??wings[st.stop.code]:undefined
  if(!row)return
  const gap=gapAt(c,st.d),dir=c.dir,look=hallLook(c,st)??plain
  const [from,to,left,right,top,front]=row
  const [q,r]=dir>0?[left,right]:[gap-right,gap-left]
  const outer=Math.max(0,-sidingAt(c,st.d))-gap/2
  // Clear of the platforms and of the loops outside them.
  // At Pungsan the stone walls of the cutting pass below the building
  // (#46864): it stands behind them and reaches over the empty bed.
  const over=st.stop.code==='K325'?5.3:1.4
  const near=Math.min(lo-over,-outer-4.2),far=Math.max(hi+over,gap+outer+4.2)
  if(over>2)for(const [x,s] of [[lo,-1],[hi,1]] as const){
    const q=x+s*(over+.7)/2,d=st.d+dir*(from+to)/2
    b.box('base',d,q,(6.5+top)/2,over-.7,top-6.5,to-from,0xd9dad6)
    b.box('base',d,q,top+.16,over-.4,.34,to-from,look.trim)
  }
  const n=Math.max(2,Math.round((to-from)/9.5)),bay=(to-from)/n
  for(const [x,y,s] of [[q,near,-1],[far,r,1]] as const){
    const deep=y-x
    if(deep<5)continue
    const mid=(x+y)/2,face=s<0?x:y,door=Math.floor(n/2)
    for(let i=0;i<n;i++){
      const d=st.d+dir*(from+(i+.5)*bay),ground=railFoot(c,d,face,-2,2,bay)
      const foot=Math.min(ground,-1)-.6,floors=Math.max(2,Math.round((top-ground)/4.1)),rise=(top-ground)/floors
      b.box('base',d,mid,(foot+top)/2,deep,top-foot,bay+.04,look.wall)
      b.box('base',d,mid,top+.16,deep+.5,.34,bay+.04,look.trim)
      for(const [u,k] of [[face,s],[s<0?y:x,-s]] as const)for(let j=0;j<floors;j++){
        if(k===s&&s*dir===front)continue
        const h=ground+(j+.56)*rise
        // Storeys below the platforms are hidden from the tracks, and those
        // behind the cutting walls of Pungsan too.
        if(k!==s&&h<(over>2?7:2.9))continue
        if(k===s&&!j&&i===door)continue
        const tall=k===s&&j===floors-1?rise*.62:rise*.42
        b.box('paint',d,u+k*.03,h,.08,tall,bay-1.5,look.glass)
        for(let m=0;m<=2;m++)b.box('paint',d+(m/2-.5)*(bay-1.5),u+k*.07,h,.1,tall,.09,look.frame??0xd9dddb)
        b.box('paint',d,u+k*.06,h-tall/2,.16,.1,bay-1.3,look.trim)
      }
      // Joints of the wall panels behind the platform (30742). Their pitch is
      // an estimate from the waiting hall of the same building.
      if(over<2){
        const u=(s<0?y:x)-s*.004,joint=new Color(look.wall).multiplyScalar(.62)
        for(let v=1.9;v<top-.2;v+=1.25)b.box('base',d,u,v,.02,.03,bay,joint)
        for(let m=0;m<4;m++)b.box('base',d+(m/4-.5)*bay,u,(.6+top)/2,.02,top-.6,.03,joint)
      }
      if(i!==door||s*dir===front)continue
      b.box('rubber',d,face+s*.03,ground+1.55,.1,3.1,bay-2,0x232c30)
      for(let m=0;m<=5;m++)b.box('steel',d+(m/5-.5)*(bay-2),face+s*.1,ground+1.55,.1,3.1,.09,0xbfc5c4)
      b.box('base',d,face+s*1.7,ground+3.5,3.6,.32,bay+1,look.trim)
      b.box('paint',d,face+s*3.52,ground+3.52,.08,.66,bay*.8,0x2357a5)
      for(const m of [-1,1])b.box('base',d+m*(bay/2-.4),face+s*3,ground+1.6,.4,3.6,.4,look.trim)
    }
    // Gable windows at both ends.
    for(const e of [from,to]){
      const d=st.d+dir*e,k=(e===to?1:-1)*dir
      for(let y=top-2;y>1;y-=4.1)b.box('paint',d+k*.03,mid,y,deep-2.4,1.5,.08,look.glass)
    }
  }
}
