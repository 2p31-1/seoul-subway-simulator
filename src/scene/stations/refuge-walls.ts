import type {Batch,ProfilePoint} from '../geometry.ts'
import type {Platform} from '../../course.ts'
import {gapAt,sidingAt} from '../way.ts'

// Walls behind the refuge tracks of the Gyeongui-Jungang line. The numbered
// boards of the photographs give the side: `munsan` lies beyond the road for
// Munsan, `yongmun` beyond the road for Yongmun. Heights above the rail and
// lengths are estimates from the photographs.
//   Sinwon 4532, 20184, 34985; Asin 957, 4530; Guksu 34984, 37965, 33550
//   Ungilsan 2097, 4534, 33556; Yangsu 427, 20088; Paldang 3055, 25830
//   Deokso 53652, 33364, 31438; Unjeong 3040, 34088; Neunggok 41488, 27927
type Kind='rib'|'plain'|'glass'|'block'|'mesh'
type Band=readonly [top:number,color:number,kind:Kind]
type Look={side:'munsan'|'yongmun',bands:readonly Band[],post:number,bay?:number,
  /** Height where the wall starts to lean over the track, and how far. */
  lean?:readonly [from:number,by:number],half?:number,off?:number,bank?:boolean,
  /** Half the stretch left out beneath the station building. */
  open?:number}
const tall=(low:number,high:number,post:number):Look=>({side:'munsan',bands:[[1.5,low,'rib'],[4.3,high,'rib']],post})
const curved=(side:Look['side']):Look=>({side,bands:[[.5,0xb4b8b4,'plain'],[1.7,0x5fb08f,'glass'],[2.9,0x5fb08f,'glass'],[4.2,0x6bb698,'glass']],post:0xd5d9d6,bay:2,lean:[1.7,.75]})
const looks:Readonly<Record<string,readonly Look[]>>={
  K131:[tall(0x3f9d6b,0xa3d6a4,0xb7bdb9)],
  K133:[tall(0x35965f,0x8ccf97,0xaab2ae)],
  K132:[{side:'munsan',bands:[[1.05,0x2f9a66,'rib'],[2,0x55b87c,'rib'],[3.3,0x6fb3a6,'glass']],post:0x9db1ab,lean:[2.4,.36]}],
  K129:[curved('munsan'),curved('yongmun')],
  K130:[{side:'yongmun',bands:[[1.7,0x3f9a4c,'rib'],[2.5,0x7fae9c,'glass'],[4.4,0x4aa65a,'rib']],post:0x9fb8a4}],
  K128:[{side:'yongmun',bands:[[1.25,0x77736b,'plain']],post:0x5f5c55,bay:6,bank:true}],
  K126:[{side:'yongmun',bands:[[2.9,0xa79f92,'block']],post:0x9a9388,bay:8},
    {side:'munsan',off:8.4,open:44,bands:[[.5,0xa9a69e,'plain'],[3,0xbdb8ae,'rib']],post:0x98958d}],
  K329:[{side:'yongmun',bands:[[2.1,0x8d8c86,'block'],[3,0xb3b9bb,'rib'],[4.2,0xc3d2d0,'glass']],post:0x7f9fc2,bay:4,lean:[3.5,.3]}],
  K321:[{side:'yongmun',bands:[[.5,0xa8a69f,'plain'],[1.4,0x3da968,'rib'],[1.85,0xcdbfae,'rib'],[2.85,0x9fb7ae,'glass'],[3.3,0xcdbfae,'rib']],post:0x8d9698,bay:4,lean:[2.85,.3]}]
}
export function refugeWall(b:Batch,st:Platform){
  const c=b.course
  if(c.line.code!=='Kc'||st.siding!=='inner')return
  for(const look of looks[st.stop.code]??[]){
    const {half=104,open}=look
    if(open===undefined)wall(b,look,st.d-half,st.d+half)
    else{wall(b,look,st.d-half,st.d-open);wall(b,look,st.d+open,st.d+half)}
  }
}
function wall(b:Batch,{side,bands,post,bay=2.6,lean,off=3.7,bank}:Look,a:number,z:number){
  // The course runs on the left of the plan, so its own refuge lies at -x.
  const c=b.course,s=(side==='yongmun')===(c.dir>0)?-1:1
  const axis=(d:number)=>(s<0?sidingAt(c,d):gapAt(c,d)-sidingAt(c,d))+s*off
  const top=bands.at(-1)![0]
  const lay=(key:string,line:ProfilePoint[],color:number)=>b.sweep(key,a,z,line,color,2,4,axis)
  const inward=(h:number)=>lean&&h>lean[0]?-s*lean[1]*((h-lean[0])/(top-lean[0]))**1.4:0
  lay('cement',[[-.13,-.9,.6],[-.13,.12],[.13,.12],[.13,-.9,.6]],0xaaa79d)
  let low=.12
  for(const [high,color,kind] of bands){
    const cuts=lean&&high>lean[0]?[low,(low+high)/2,high]:[low,high]
    lay(kind==='glass'?'glass':kind==='plain'||kind==='block'?'cement':'paint',cuts.map(h=>[inward(h),h]),color)
    // Shadow lines of folded sheets, joints of split-faced blocks.
    const step=kind==='rib'?.24:kind==='block'?.3:0
    if(step)for(let y=low+step;y<high-.05;y+=step){
      const x=inward(y)-s*.03
      lay('paint',[[x,y],[x,y+.035]],shade(color,.8))
    }
    if(kind==='glass'||high===top){
      const x=inward(high)
      lay('steel',[[x-.05,high-.04],[x-.05,high+.04],[x+.05,high+.04],[x+.05,high-.04]],post)
    }
    low=high
  }
  const n=Math.round((z-a)/bay),straight=lean?.[0]??top
  for(let i=0;i<=n;i++){
    const d=a+(z-a)*i/n,x=axis(d)
    b.box('steel',d,x-s*.07,(straight+.12)/2,.14,straight-.12,.13,post)
    if(lean){
      const mid=(straight+top)/2,at=(h:number,up=0)=>b.coord(d,x-s*.07+inward(h),h+up)
      b.rod('steel',at(straight),at(mid),.09,post);b.rod('steel',at(mid),at(top,.16),.08,post)
    }
  }
  if(!bank)return
  // Grass rises behind the concrete foot, with a thin green fence above it.
  const rise=[[.05,top-.05],[3.2,top+.95],[7,top+2.1],[11,-6.2],[.05,-6.2]] as const,grass=0x7f8b55
  b.sweep('bed',a,z,rise.slice(0,4).map(([x,h])=>[s*x,h] as ProfilePoint),grass,4,4,axis)
  for(const d of [a,z]){
    const [p,q,r,t,u]=rise.map(([x,h])=>b.coord(d,axis(d)+s*x,h))
    b.quad('bed',p,q,r,t,grass,4);b.quad('bed',p,t,u,u,grass,4)
  }
  const m=Math.round((z-a)/3)
  for(let i=0;i<=m;i++)b.pole('steel',a+(z-a)*i/m,axis(a+(z-a)*i/m)+s*1.5,top+1,.03,1.3,0x4fae5b)
  for(const y of [.75,1.1,1.45])lay('steel',[[s*1.5,top+y],[s*1.5,top+y+.02]],0x5cb868)
}
const shade=(color:number,k:number)=>[16,8,0].reduce((v,n)=>v|Math.round((color>>n&255)*k)<<n,0)
