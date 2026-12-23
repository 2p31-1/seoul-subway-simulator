import {incheon1Guide} from './incheon1-guide.ts'
import type {Platform} from '../../course.ts'
import {HALF,PI,tint,type Batch} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import {stationHall} from '../concourse.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import type {signs} from '../signs.ts'
import {silver,ceiling,flat,mouth,pavement,posts,type Plan,type Style} from './fit-out.ts'
import {access,hallSill,aisle,hood,lid,type X} from './incheon2-underground.ts'
import {stone} from './incheon2.ts'

// Incheon Line 1 has an island at Jakjeon, Sinyeonsu and Dongmak, and two
// islands with a turning road between them at Bakchon and Int'l Business
// District. One row of posts stands along the middle. Stairs, boards, maps
// and benches keep to that row, and screen doors line both edges.
// Photographs are listed in docs/seoul-underground-platforms.md. Dimensions
// and the plan of the stairs are estimates.
export const block=3.3
export function islands(b:Batch,st:Platform,aprons:Apron[],labels:ReturnType<typeof signs>,
  a:number,z:number,f:number,y:number,plan:Plan,style:Style){
  const {dir,line}=b.course,{bank}=style,old=style.hood==='tubes'
  const survey=stationSurvey(line.code,st.stop.code),detail=platformDetails(line.code,st.stop.code,0)
  const at=(t:number)=>st.d+t*dir,end=Math.min(st.d-a,z-st.d)
  const run=(from:number,to:number,draw:(lo:number,hi:number)=>void)=>{
    const p=at(from),q=at(to);draw(Math.min(p,q),Math.max(p,q))
  }
  const span=(from:number,to:number,pitch:number,draw:(t:number,i:number)=>void)=>{
    for(let i=Math.ceil(from/pitch-1e-6);i*pitch<=to+1e-6;i++)draw(i*pitch,i)
  }
  const beside=(t:number,reach=mouth)=>Math.abs(Math.abs(t)-bank)<reach
  const bays=[[-end,-bank-mouth],[-bank+mouth,bank-mouth],[bank+mouth,end]] as const
  const roof=f+3.55,upper=y+2.1,white=tint(0xe9e8e4,3.1)
  const pale=tint(detail.ceiling??survey.ceiling??0xd0cecb,.86)

  // The box around the tracks. Its walls are seen across the outer roads.
  const left=-2.48,right=aprons[0].left+aprons.at(-1)!.right-left
  lid(b,a,z,left,right,y+.16,[at(-bank),at(bank)],aprons.map(p=>[(p.left+p.right-block)/2,(p.left+p.right+block)/2] as const))
  const tile=plan.wall==='tile',back=tile?'square-tile':'paint'
  // The eastern platform of Dongmak is shut and unlit, beyond the track
  // towards Geomdan. That road lies on the near side of the return trip.
  const shut=st.stop.code==='I132'?dir:0
  for(const x of [left,right]){
    if(shut&&(x===right)===(shut>0)){unlit(b,st,a,z,f,y,x,shut,plan,{at,run,end,bank});continue}
    const o=x===left?.012:-.012,shade=tint(plan.color??0xb8bab4,.62)
    b.sweep(back,a,z,[[x,-.36,.3],[x,1.3,.75],[x,2.7,1],[x,y+.16,.55]],shade,tile?.69:1.8,2.4)
    for(const [h,k,c] of plan.stripes??[])b.sweep(back,a,z,[[x+o,f+h],[x+o,f+h+k]],tint(c,.62),tile?.69:1.8,2.4)
    if(tile)continue
    // Large panels in courses of .75 m.
    for(const h of [.2,.95,1.7,2.45,3.2])b.sweep('base',a,z,[[x+o,h],[x+o,h+.014]],0x4c524d)
    for(let d=a+1.2;d<z;d+=2.4)b.quad('base',b.coord(d-.007,x+o,-.3),b.coord(d+.007,x+o,-.3),b.coord(d+.007,x+o,3.9),b.coord(d-.007,x+o,3.9),0x4c524d)
  }

  for(const [index,p] of aprons.entries()){
    const mid=(p.left+p.right)/2,half=(p.right-p.left)/2,inner=half-block/2
    for(const s of [-1,1]){
      const x:X=u=>mid+s*(half-u)
      // The face towards the turning road belongs to the same direction.
      const inward=aprons.length>1&&(s>0)===!index,far=aprons.length>1?!!index:s>0
      if(old)hood(b,a,z,x,f,roof,y,{},silver)
      else flat(b,a,z,x,f,roof,y,at,end,span)
      ceiling(b,plan,x,half,roof,pale,style.hood,at,run,span,bays,end,beside,inner)
      pavement(b,plan,x,half,f,at,run,span,end,beside,bank,inner)

      // Tall boards on the posts, facing the doors.
      for(const t of [-58.8,-8.4,8.4,58.8]){
        const w=old?.95:1.2,h=old?1.9:.882,c=old?1.6:1.55,q=mid+s*.6
        b.box('rubber',at(t),q,f+c,.12,h+.08,w+.08,style.plaque.back??0x2a2c2f)
        b.face(labels.nameFor(far,inward),at(t),q+s*.066,f+c,w,h,s*HALF)
      }
      for(const t of [-12.6,12.6])b.face(labels.map,at(t),mid+s*.034,f+1.5,2.4,.6,s*HALF)
      const hang=(t:number,u:number,w:number,h:number,k:number,key:string|((v:number)=>string),dark:number,deep=.15)=>{
        for(const o of [-.32,.32])b.box('rubber',at(t),x(u+o*w),(roof+h)/2,.032,roof-h,.032,0x24262a)
        b.box('rubber',at(t),x(u),h,w+.08,k+.07,deep,dark)
        for(const v of [-1,1])b.face(typeof key==='string'?key:key(v),at(t)+v*(deep/2+.007),x(u),h,w,k,v>0?PI:0)
      }
      const boards=style.signs,wide=Math.min(boards.width,2.4)
      const guide=(v:number)=>incheon1Guide(b,st,!far,v*s*b.course.layoutSign(st.d)<0)
      for(const t of boards.platform)hang(t,2,wide,f+2.68,wide*(boards.tall??.192*boards.width)/boards.width,guide,boards.dark,boards.deep)
      for(const t of boards.exit)hang(t,1.9,1.8,f+2.68,.38,labels.exit,0xe9c51d)
      for(const t of boards.led)hang(t,1.95,2,f+2.7,.57,labels.led,0x15171a)
    }
    const middle:X=u=>mid+u-aisle-block/2
    for(const k of [-1,1])access(b,middle,aisle+block,f,roof,upper,t=>at(k*(bank+t)),
      (from,to,draw)=>run(k*(bank+from),k*(bank+to),draw),white,dir*k,true,false,dir*k>0&&stationHall(st)?hallSill(f):upper)
    if(plan.posts)posts(b,plan.posts,u=>mid+u,f,roof,at,end,beside,0)

    for(const t of [-12.6,12.6]){
      for(const o of [-1.32,1.32])b.box('steel',at(t)+o,mid,f+1.08,.07,2.16,.07,0x8b8e92)
      b.box('rubber',at(t),mid,f+1.62,.06,1.1,2.57,0x2a2c2f)
    }
    // Slatted planks on two blocks of granite; Songdo has steel legs.
    for(const t of [-63,-54.6,-4.2,4.2,54.6,63])if(Math.abs(t)<end-3){
      b.box('paint',at(t),mid,f+.44,.42,.08,1.9,old?0x8a5f45:0xa9622f)
      for(const o of [-.78,.78])b.box(old?'granite':'steel',at(t)+o,mid,f+.2,.44,.4,old?.34:.08,old?stone(0xb0aca6,6):0x8f9294)
    }
    for(const t of [-18.25,65.75])if(Math.abs(t)<end-2){
      b.box('paint',at(t),mid,f+.92,.8,1.84,.72,old?0x2f6f45:0x2f5fa8)
      for(const s of [-1,1])b.box('light',at(t),mid+s*.405,f+1.3,.01,.84,.5,0xb9cbd6)
    }
    for(const t of [-.67,17.47]){
      b.box('steel',at(t),mid,f+1.05,.5,.72,.12,0xb9bbb9)
      b.box('red',at(t-.066),mid,f+1.22,.18,.18,.014,tint(0xb02020,.8))
    }
  }
}

type Place={at:(t:number)=>number;run:(from:number,to:number,draw:(lo:number,hi:number)=>void)=>void;end:number;bank:number}
function unlit(b:Batch,st:Platform,a:number,z:number,f:number,y:number,wall:number,q:number,plan:Plan,{at,run,end,bank}:Place){
  const near=wall-q*(2.48-st.edge),far=near+q*9,back=far+q*(st.edge+2.48),mid=(near+far)/2,roof=f+3.55
  const shade=tint(plan.color??0xa3b39f,.3),floor=tint(0x8c857d,.42),grey=0x3a3b39
  const between=(u:number,v:number)=>u<v?[u,v]:[v,u]
  const [l,r]=between(near,far),[o,e]=between(wall,back)
  b.sweep('bed',a,z,[[o,-.41],[e,-.41]],0x4f4e4c,2.8)
  b.sweep('cement',a,z,[[l,-.41],[l,.37],[l+.135,f-.15],[r-.135,f-.15],[r,.37],[r,-.41]],0x6d6c67,2)
  b.sweep('granite',a,z,[[l,f-.16],[l,f],[r,f],[r,f-.16]],floor,2.12,1.55)
  for(const u of [near+q*.79,far-q*.79])b.sweep('bumps',a,z,[[u-.152,f+.014],[u+.152,f+.014]],tint(0xcdb573,.42),.304,2)
  b.sweep('light',a,z,[[l,roof],[r,roof]],tint(0xb9bcb2,.16),1,2.1)
  for(const u of [l,r])b.sweep('cement',a,z,[[u,roof],[u,y+.16]],grey,2)
  b.sweep('cement',a,z,[[o,y+.16],[e,y+.16]],grey,2)
  b.sweep('paint',a,z,[[back,-.41],[back,y+.16]],shade,1.8,2.4)
  for(const h of [.95,1.7,2.45,3.2])b.sweep('base',a,z,[[back-q*.012,h],[back-q*.012,h+.014]],0x2c302d)
  for(const d of [a,z])b.box('cement',d,(near+back)/2,(y-.41)/2,Math.abs(back-near),y+.41,.28,0x5c5d5a)
  if(plan.posts)posts(b,{...plan.posts,dim:.32},u=>mid+u,f,roof,at,end,(t,reach=mouth)=>Math.abs(Math.abs(t)-bank)<reach,0)
  const middle:X=u=>mid+u-aisle-block/2
  for(const k of [-1,1])access(b,middle,aisle+block,f,roof,roof+.6,t=>at(k*(bank+t)),
    (from,to,draw)=>run(k*(bank+from),k*(bank+to),draw),tint(0xb9b8b3,.4),b.course.dir*k,true,true)
}

/** Screens along the turning road, which stay shut. The leaves and panes
 * share plain sheets of glass; the outer screens have the full detail. */
export function shutScreens(b:Batch,a:number,z:number,positions:number[],edge:number,s:number,f:number,width:number){
  const x=edge+s*.18,top=f+2.27,frame=0xe2e5e7,q=x-s*.045,p=(d:number,u:number,h:number)=>b.coord(d,u,h)
  b.sweep('base',a,z,[[x-.12,top,.57],[x-.12,top+.65],[x+.12,top+.65],[x+.12,top],[x-.12,top,.57]],frame)
  for(const [h,k,c] of [[0,.19,0x93989c],[2.19,.07,0x222528]])
    b.sweep('base',a,z,[[q-.046,f+h],[q-.046,f+h+k],[q+.046,f+h+k],[q+.046,f+h]],c)
  b.sweep('paint',a,z,[[x+s*.124,top+.068],[x+s*.124,top+.099]],parseInt(b.course.line.color.slice(1),16))
  b.sweep('glass',a,z,[[q,f+.19],[q,top-.07]],0x95abb0)
  for(const k of [-1,1])b.sweep('paint',a,z,[[q+k*.022,f+1.003],[q+k*.022,f+1.043]],0x9ebec3)
  const post=(d:number,w:number,c:number)=>{for(const k of [-1,1]){
    const u=q+k*.062
    b.quad('base',p(d-w/2,u,f),p(d+w/2,u,f),p(d+w/2,u,top),p(d-w/2,u,top),c)
  }}
  for(const [i,d] of positions.entries()){
    for(const o of [-1,1])b.box('base',d+o*(width*.5+.023),x,f+1.137,.235,2.274,.111,frame)
    post(d,.13,0x1d2226)
    const next=positions[i+1]
    if(next)for(const k of [0,1/3,2/3,1])post(d+width/2+.12+(next-d-width-.24)*k,.08,0x9a9fa3)
  }
}
