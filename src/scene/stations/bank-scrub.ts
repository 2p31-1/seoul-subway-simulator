import {random,type Batch} from '../geometry.ts'
import type {Course} from '../../course.ts'
import {platformEnd} from '../turnout.ts'
import {bankSurface,railFoot} from '../rail-ground.ts'
import {tree} from '../seoul-facades.ts'
import {barriers,vergeLand} from '../verge.ts'
import {roadBoxes} from './road-boxes.ts'

// 경강선 둑길 양옆의 덤불. 운전실 영상 y1SC3C0GhiI 1662–1686초, 2226–2253초,
// 2424–2439초, 2796–2850초에서 자갈 턱 바로 바깥부터 이어진다. 빽빽한 정도와
// 키는 영상에서 어림했다. 논 위 둑과 역 구내는 비워 둔다.
const pitch=1.9
// 덤불로 덮인 깎은 비탈과 그 앞의 낮은 콘크리트 턱: 2232–2241초 왼쪽,
// 2832–2847초 양쪽. 1206–1212초 왼쪽은 턱 없이 산비탈이 바로 내려온다.
// 2022–2043초는 이천 앞, 2583–2616초는 부발과 세종대왕릉 사이의 두 육교 둘레,
// 2820–2840초는 세종대왕릉 뒤 두 상자 사이다. 2904–2931초는 그 뒤 굴을 나온 다음이다. 거리는 도로 상자와 굴 입구를
// 지나는 시각 사이에서 나누었고 높이는 전차선 기둥에 견준 추정이다. side는 여주 방향 기준이다.
type Cut=[station:string,from:number,to:number,side:1|-1,height:number,curb?:0]
const cuts:Cut[]=[['K414',2185,2450,-1,13,0],['K417',2860,3075,-1,6.5],['K419',1672,1800,-1,7],['K419',1672,1800,1,7.5],
  ['K419',3183,3655,1,8.6],['K419',3270,3600,-1,7.4],['K419',3785,3965,-1,6,0],
  ['K416',7140,7545,-1,7],['K416',7140,7545,1,8],['K418',5400,5690,-1,6.6],['K418',5400,5690,1,6.6],
  ['K418',5815,5935,1,5.5,0],['K418',6060,6300,-1,6.6],['K418',6060,6300,1,6.8],['K419',1055,1598,-1,7.6],['K419',1055,1598,1,7.8]]
const foot=5.15,brow=13.5
export const cutBanks=(c:Course)=>c.line.code!=='Kh'?[]:cuts.map(([code,from,to,side,height,curb=.9])=>{
  const st=c.stations.find(s=>s.stop.code===code)!,p=st.d+c.dir*from,q=st.d+c.dir*to
  let a=Math.min(p,q),z=Math.max(p,q)
  // Stop at the mouth of the bore.
  while(z>a&&c.tunnel(z))z-=1
  while(a<z&&c.tunnel(a))a+=1
  return {a,z,side:side*c.dir,height,curb}
})
/** Height of the cut slope at distance d and offset x from the outer rail axis. */
function cutRise(c:Course,d:number,side:number,offset:number){
  const cut=cutBanks(c).find(r=>r.side===side&&d>r.a&&d<r.z)
  if(!cut||offset<foot)return
  const ease=(v:number)=>{const t=Math.min(1,Math.max(0,v/32));return t*t*(3-2*t)}
  const open=(q:number)=>c.tunnel(q)?1:0
  const f=Math.max(open(cut.a-3),ease(d-cut.a))*Math.max(open(cut.z+3),ease(cut.z-d))
  return cut.curb*Math.min(1,f*3)-(cut.curb?0:.45)+(cut.height*(.94+.06*Math.sin(d*.09))-cut.curb)*f*Math.min(1,(offset-foot)/(brow-foot))
}
function cutSlope(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number){
  const c=b.course
  for(const cut of cutBanks(c)){
    const u=Math.max(a,cut.a+.1),v=Math.min(z,cut.z-.1)
    if(cut.side!==side||v-u<.1)continue
    const n=Math.ceil((v-u)/6),green=bankSurface(b),flip=side*c.layoutSign(u)<0
    const at=(d:number,x:number,y:number)=>b.coord(d,axis(d)+side*x,y)
    const face=(key:string,d:number,e:number,x:number,h:(d:number)=>number,w:number,k:(d:number)=>number,color:number,tile:number)=>{
      const q=[at(d,x,h(d)),at(e,x,h(e)),at(e,w,k(e)),at(d,w,k(d))] as const
      if(flip)b.quad(key,q[3],q[2],q[1],q[0],color,tile)
      else b.quad(key,...q,color,tile)
    }
    for(let i=0;i<n;i++){
      const d=u+(v-u)*i/n,e=u+(v-u)*(i+1)/n
      const rise=(x:number)=>(q:number)=>cutRise(c,q,side,x)??0
      if(cut.curb)face('cement',d,e,foot-.3,()=>-1.6,foot-.3,rise(foot),0xbfc6ca,2.5)
      if(cut.curb)face('cement',d,e,foot-.3,rise(foot),foot,rise(foot),0xcbd2d5,2.5)
      face(green,d,e,foot,rise(foot),9.3,rise(9.3),0xe2e0c4,23)
      face(green,d,e,9.3,rise(9.3),brow,rise(brow),0xe2e0c4,23)
      face(green,d,e,brow,rise(brow),20,rise(brow),0xffffff,23)
      face(green,d,e,20,rise(brow),42,()=>-4,0xffffff,23)
    }
  }
}
export function bankScrub(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number){
  const c=b.course
  if(c.line.code!=='Kh')return
  cutSlope(b,a,z,side,axis)
  if(!b.kit.has('Seoul foliage'))return
  const p=c.before((a+z)/2),q=c.stations[p.index+1]
  if(!q)return
  const land=vergeLand.get(c),origin=c.dir>0?p.d:q.d
  const from=platformEnd(c,p,1)+45,to=platformEnd(c,q,-1)-45
  const bank=side*c.layoutSign((a+z)/2)*c.dir
  const runs=barriers(c,a-4,z+4).filter(r=>!r.side||r.side===side)
  const boxes=roadBoxes(c)
  // The same place looks the same whichever way the train runs.
  const west=Number((c.dir>0?p:q).stop.code.slice(1))%7
  const start=Math.min((a-origin)*c.dir,(z-origin)*c.dir),finish=start+z-a
  // Fixed slots from the same station keep every bush in place both ways.
  for(let i=Math.floor(start/pitch);i*pitch<finish;i++){
    const rng=random(Math.imul(i+7,2654435761)^(bank>0?0x51f1:0x2c93)),s=(i+rng())*pitch,d=origin+c.dir*s
    if(d<a||d>=z||d<from||d>to||c.tunnel(d-12)||c.tunnel(d+12))continue
    if(runs.some(r=>d>r.first-3&&d<r.last+3)||boxes.some(r=>{const m=r.kind==='frame'||r.kind==='mapped'?1.5+Math.abs(r.skew)*9:14;return d>r.a-m&&d<r.z+m}))continue
    // Long thickets with short open stretches between them.
    const rise=cutRise(c,d,side,9)
    const cover=rise?2:Math.sin(s*.021+bank*2.1+west)+Math.sin(s*.13+bank)*.45
    if(cover<-.8+rng()*.5)continue
    for(const [near,spread,low,high] of rise?[[5.6,2.4,.7,1.2],[7.8,2.6,.9,1.7],[10.2,3.4,1.2,2.4],[13.6,3.4,4,3.2]]:[[4.9,1,1,1.6],[6.6,2.2,2,2.7]]){
      const offset=near+rng()*spread,height=low+rng()*high,width=1.5+height*.55+rng()*.8,salt=rng()*4294967296
      // Every third slot has a full tree on the brow.
      if(rng()<(near>13?.66:.18))continue
      const x=axis(d)+side*offset
      // The shoulder falls away on a bank and meets the ground in a field.
      const slope=offset<5.9?-1.64-(offset-4.8)*1.53:-3.32
      const y=cutRise(c,d,side,offset)??Math.max(slope,Math.min(2.5,railFoot(c,d,x,slope)))
      const at=b.coord(d,x,y)
      if(land&&!land.plantingClear(at.x,at.z,width))continue
      tree(b,at.x,at.y,at.z,height,random(salt),width,true)
    }
  }
}
