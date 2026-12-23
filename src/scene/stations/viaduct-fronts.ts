import type {Platform} from '../../course.ts'
import {HALF,type Batch,type ProfilePoint} from '../geometry.ts'
import {gapAt,sidingAt} from '../way.ts'
import type {Labels} from './house-parts.ts'

// Street sides of five stations on viaducts whose ticket hall lies below the
// tracks: Guri, Dosim, Ungilsan, Geumgok and Gulbongsan. Cladding, columns and
// entrances follow the street photographs in docs/seoul-station-survey.md.
// Bay widths, depths and the side that carries the name are estimates. No
// photograph shows where the large name stands at the last two.
type Front=(p:Pen,labels:Labels,named:boolean)=>void
type Pen={
  // Distance along the line from the middle of the platform, then outwards
  // from the edge of the deck, then height above the rail.
  half:number,floor:number,s:number,
  ground(u:number,v:number):number
  box(key:string,u:number,v:number,y:number,along:number,deep:number,high:number,color:number):void
  // Box standing on the ground. `low` and `high` count from there.
  stand(key:string,u:number,v:number,low:number,high:number,along:number,deep:number,color:number):void
  band(from:number,to:number,line:[v:number,y:number][],color:number,key?:string):void
  rod(a:[number,number,number],b:[number,number,number],r:number,color:number):void
  quad(color:number,...points:[number,number,number][]):void
  column(u:number,v:number,r:number,top:number,color:number):void
  sign(key:string,u:number,v:number,y:number,w:number,h:number):void
}
const blue=0x2357a5,white=0xe9eae7,steel=0xc3c9ca,dark=0x26343c

/** Glazed doors with frames and the blue strip over them. */
function entrance(p:Pen,u:number,v:number,along:number,high:number,leaves:number,strip=along*.8){
  p.stand('glass',u,v,0,high,along,.08,dark)
  for(let i=0;i<=leaves;i++)p.stand('steel',u-along/2+along*i/leaves,v+.06,0,high,.09,.1,steel)
  p.stand('steel',u,v+.06,2.25,2.33,along,.1,steel)
  if(strip)p.stand('paint',u,v+.2,high+.05,high+.65,strip,.3,blue)
}

/** Guri: grey panels between roundels, over a green covered footbridge
 *  (25818, 27333, 27171). */
const guri:Front=(p,labels,named)=>{
  const {half,floor:f}=p,panel=0xcac9c4,seam=0xaaa9a4,green=0x2f9560
  p.band(-half,half,[[.16,-2.7],[.16,f+1.02]],panel)
  for(const y of [-1.6,-.4,.8])p.band(-half,half,[[.172,y],[.172,y+.05]],seam)
  p.band(-half,half,[[.16,f+3.5],[.16,6.7],[-.3,6.7]],panel)
  const n=Math.round(2*half/8),step=2*half/n
  for(let i=0;i<=n;i++){
    const u=-half+i*step
    p.box('base',u,.2,(f+4.5)/2,1.3,.34,3.6,panel)
    p.rod([u,.3,5.75],[u,.5,5.75],.52,0xb7b6b1)
    if(i<n)p.box('paint',u+step/2,.1,f+2.26,.09,.12,2.4,0xe0e3e2)
  }
  if(named){
    // Covered way hung along the wall, with square green panes.
    const from=16,to=half-4,foot=-3.7
    p.band(from,to,[[.2,foot],[3.1,foot],[3.1,foot+.75],[2.9,foot+.75]],green)
    p.band(from,to,[[3,foot+.75],[3,-1.15]],0x2e8d68,'glass')
    p.band(from,to,[[3,-1.15],[2.6,-.5],[1.7,-.1],[.2,.05]],0x77b39a,'glass')
    for(const y of [foot+.8,-2.2,-1.2])p.band(from,to,[[3.05,y],[3.05,y+.08]],white)
    const m=Math.round((to-from)/2.4),pitch=(to-from)/m
    for(let i=0;i<=m;i++){
      const u=from+i*pitch
      p.box('paint',u,3.03,-2.05,.09,.1,1.9,white)
      p.rod([u,3,-1.15],[u,1.7,-.08],.045,white)
      if(i%6===3)p.column(u,2.3,.3,foot,0xb9bab5)
    }
    p.box('paint',34,.42,.95,8.6,.2,2.1,0x4f8fd6)
    if(labels.exterior)p.sign(labels.exterior,34,.55,.95,9.4,1.88)
  }
  // White hall below the deck. A ticket hall that can be entered fills the
  // space from 0.3 m inside the edge of the deck, so only its skin stands here.
  p.stand('base',0,-.18,0,5,44,.16,0xe3e2dc)
  for(const y of [1.6,3.2])p.stand('base',0,-.09,y,y+.05,44,.03,0xb5b4ae)
  entrance(p,-7,-.04,7.4,3,5,0);entrance(p,7,-.04,7.4,3,5,0)
  p.stand('paint',0,.1,3.05,3.7,27,.3,0x3f7cc4)
}

/** Dosim: a panelled shell swelling out under tall glazing, louvres beside a
 *  glass lift and a round-columned hall (19032, 31793, 38009). */
const dosim:Front=(p,labels,named)=>{
  const {half,floor:f}=p,shell=0xdedcd6,seam=0xb3b0aa,soffit=0xdac9b8
  p.band(-half,half,[[.1,f+1.05],[1.1,f+.7],[1.25,f-.3],[.9,-1.4]],shell)
  p.band(-half,half,[[.9,-1.4],[-.28,-2.27]],0xc9c3bb)
  for(let u=-half+3;u<half;u+=3){
    p.rod([u,1.12,f+.68],[u,1.27,f-.3],.02,seam)
    p.rod([u,1.27,f-.3],[u,.92,-1.4],.02,seam)
  }
  // Roof edge thrown out over the street.
  p.band(-half,half,[[2.7,7.2],[.05,6.15]],soffit)
  p.band(-half,half,[[2.7,7.2],[2.75,7.5]],0x9c9a96)
  p.band(-half,half,[[2.75,7.5],[.05,6.75]],0xb4b2ad)
  // Louvres over the middle of the forward half.
  for(let y=f+1.2;y<6;y+=.42)p.band(20,42,[[.5,y],[.2,y+.16]],0xcfd3d4,'paint')
  for(const u of [20,31,42])p.box('paint',u,.3,(f+7)/2,.14,.3,5,0xbfc4c5)
  p.column(46,2.2,1.5,5.6,0x8db7b0)
  for(let k=0;k<8;k++){
    const t=Math.PI*k/4,g=p.ground(46,2.2)
    p.rod([46+1.54*Math.cos(t),2.2+1.54*Math.sin(t),g],[46+1.54*Math.cos(t),2.2+1.54*Math.sin(t),5.7],.05,0x4d6d69)
  }
  // Hall behind columns that carry the shell.
  p.stand('base',0,-.2,3.4,p.floor-p.ground(0,-.2)-3.6,52,.18,shell)
  p.stand('glass',0,-.2,0,3.4,52,.1,0x53706f)
  for(let u=-26;u<=26;u+=2)p.stand('steel',u,-.1,0,3.4,.08,.12,steel)
  for(const y of [1.1,2.25,3.36])p.stand('steel',0,-.1,y,y+.07,52,.12,steel)
  for(let u=-24;u<=24;u+=8)p.column(u,.5,.42,-1.75,0xe2e0da)
  p.stand('paint',4,.1,3.45,4.05,13,.24,blue)
  if(named&&labels.exterior)p.sign(labels.exterior,-14,.5,4.4,11.5,2.3)
}

/** Ungilsan: white bands under the green windbreak, on round white columns
 *  with a square porch in front (19113, 31786). */
const ungilsan:Front=(p,labels,named)=>{
  const {half}=p
  p.band(-half,half,[[-.9,-2.9],[.12,-2.7],[.12,.95],[-.05,.95]],white)
  for(const y of [-1.75,-.85,.05])p.band(-half,half,[[.132,y],[.132,y+.07]],0xaeb2b0)
  for(let u=-half+6;u<half;u+=9){
    if(Math.abs(u)<5)continue
    p.column(u,-1.3,.62,-2.8,0xe3e4e0)
    p.column(u,-1.3,.65,p.ground(u,-1.3)+.35,0x3a3d3e)
  }
  // Ticket hall set back, with the glazed corner room beside the porch.
  p.stand('base',-12,-3.4,0,4.4,15,3.6,white)
  p.stand('glass',-11,-1.55,.5,3.4,9,.12,0x34454b)
  for(let i=0;i<=5;i++)p.stand('steel',-15.5+1.8*i,-1.46,.5,3.4,.12,.1,white)
  p.stand('steel',-11,-1.46,1.9,2.02,9,.1,white)
  p.stand('base',0,-3.6,0,4.6,9.4,3.2,0xd9dad6)
  entrance(p,0,-1.95,5.6,2.8,4,0)
  // Porch on two square pillars.
  for(const k of [-1,1]){
    p.stand('base',k*2.75,3.3,0,3.4,.85,.85,0xeceeea)
    p.stand('rubber',k*2.75,3.3,-.2,.22,.88,.88,0x35383a)
  }
  p.stand('base',0,1.3,3.4,4.5,6.9,5.6,white)
  p.stand('paint',0,4.16,3.62,4.24,6.3,.14,blue)
  if(named&&labels.exterior)p.sign(labels.exterior,10.5,.3,-.85,10.4,2.08)
}

/** Geumgok: bare concrete ribs over a stair between white pillars, under a
 *  silver box (31520). */
const geumgok:Front=p=>{
  const {half}=p,concrete=0xa9a498
  for(let u=-half+1.2;u<half;u+=2.4)p.box('base',u,-1.1,-1.6,.42,2.3,.5,concrete)
  p.band(-half,half,[[.06,-1.5],[.06,-.4]],0xb9b4a8)
  // Tiled block around the stair, and the entrance in front of it.
  p.stand('base',0,-.19,0,-1.85-p.ground(0,-.19),17,.18,0xc9c3b4)
  for(let y=1.1;y<5;y+=1.1)p.stand('base',0,-.08,y,y+.04,17,.05,0xa7a193)
  for(let u=-7.5;u<=7.5;u+=1.5)p.stand('base',u,-.08,0,5,.04,.05,0xa7a193)
  p.stand('rubber',0,-.07,0,3.3,6.2,.12,0x1c2124)
  for(let i=0;i<9;i++)p.stand('base',1.2,2.1-.27*i,-.3,.16*(i+1),3.4,.27,i%2?0x8c8a84:0x9a9892)
  p.stand('steel',-1.9,.9,0,1.05,.12,3.4,0x7a8184);p.stand('steel',-.6,.9,0,1.05,.12,3.4,0x7a8184)
  for(const k of [-1,1]){
    p.stand('base',k*3.75,2.2,0,3.3,1.15,.8,0xeeefec)
    p.stand('glass',k*3.75,.7,.9,3.1,.08,2.3,0x5b9a86)
    p.stand('base',k*3.75,.7,0,.9,.3,2.3,0xd9d8d2)
  }
  p.stand('base',0,1.2,3.3,4.4,10.2,3.6,0xb7bbbc)
  p.stand('steel',0,3.03,3.3,4.4,10.3,.1,0xd5d9da)
  p.stand('paint',0,3.12,3.55,4.15,7.4,.12,blue)
}

/** Gulbongsan: yellow shell and blue louvres over the viaduct, brown tiles
 *  and a round white canopy at the foot (53962, 31631). */
const gulbongsan:Front=p=>{
  const {half,floor:f}=p,yellow=0xc6ab46,tile=0x7f6a5f,seam=0xa08c80
  // Bays of ribbed yellow take turns with louvred ones.
  const n=Math.round(2*half/12),step=2*half/n
  for(let i=0;i<n;i++){
    const u=-half+i*step,w=u+step
    if(i%2){
      p.band(u,w,[[.1,-1.1],[.1,f+1.05]],0xc4c6c3)
      for(let y=-.8;y<f+.9;y+=.38)p.band(u+.2,w-.2,[[.34,y],[.12,y+.2]],0x44688c,'paint')
      continue
    }
    p.band(u,w,[[.1,-1.1],[.52,-.9],[.62,-.1],[.46,f+.7],[.1,f+1.05]],yellow)
    for(let d=u+.8;d<w;d+=.8)p.rod([d,.63,-.85],[d,.64,-.1],.025,0xa88f38)
  }
  p.band(-half,half,[[-.28,-2.6],[.16,-2.5],[.16,-1.1]],0xaaa79d)
  // Brown tiled hall with a light panel on the wall.
  p.stand('base',4,-.19,0,4.4,46,.18,tile)
  for(let y=.73;y<4.3;y+=.73)p.stand('base',4,-.09,y,y+.03,46,.03,seam)
  for(let u=-18;u<27;u+=1.5)p.stand('base',u,-.09,0,4.4,.03,.03,seam)
  p.stand('paint',17,-.05,1.2,3.4,8.2,.1,0xd9d6cc)
  for(const [u,y,w,c] of [[14.8,2.4,1.5,0xb9543f],[17,2,1.9,0xc7a24a],[19.2,2.7,1.3,0x7d9a5b]] as const)p.stand('paint',u,.01,y-.3,y+.3,w,.06,c)
  entrance(p,0,0,10,3,6,7)
  // Lens of white panels on one forked column, over curved steps.
  const m=14,arc=(k:number,r:number):[number,number]=>[13*r*Math.cos(Math.PI*k/m),7*r*Math.sin(Math.PI*k/m)-.1]
  const g=p.ground(0,3)
  for(let k=0;k<m;k++){
    const [a,b]=arc(k,1),[c,d]=arc(k+1,1),[e,h]=arc(k,.4),[i,j]=arc(k+1,.4)
    p.quad(k%2?0xe3e4e1:0xdcdeda,[a,b,g+4.7],[c,d,g+4.7],[i,j,g+4.2],[e,h,g+4.2])
    p.quad(0xe3e4e1,[e,h,g+4.2],[i,j,g+4.2],[0,-.1,g+4.1],[0,-.1,g+4.1])
    p.quad(0xc7c9c5,[a,b,g+4.85],[c,d,g+4.85],[0,-.1,g+5.3],[0,-.1,g+5.3])
    p.rod([a,b,g+4.78],[c,d,g+4.78],.16,0xb98a55)
    for(let t=0;t<3;t++){
      const r=.86-.07*t,[x,v]=arc(k,r),[y,w]=arc(k+1,r),top=g+.17*(t+1)
      p.quad(t%2?0xa9a7a1:0x9d9b95,[x,v,top-.4],[y,w,top-.4],[y,w,top],[x,v,top])
      p.quad(0xb9b7b0,[x,v,top],[y,w,top],[y,-.1,top],[x,-.1,top])
    }
  }
  for(const u of [-6.5,6.5]){
    p.column(u,3.6,.22,g+4.4,white)
    p.stand('base',u,3.6,0,1.1,.7,.7,0xdcddd9)
    for(const k of [-1,1])for(const o of [-1,1])p.rod([u,3.6,g+3.4],[u+1.1*k,3.6+.9*o,g+4.4],.06,white)
  }
}

const fronts:Record<string,{draw:Front,/** Loop tracks lie outside the platforms. */outer?:boolean}>={
  'Kc K123':{draw:guri},'Kc K127':{draw:dosim},'Kc K129':{draw:ungilsan,outer:true},
  'Kf P127':{draw:geumgok},'Kf P135':{draw:gulbongsan}
}
const front=(line:string,code:string)=>fronts[line.slice(0,2)+' '+code]
export const viaductFront=(line:string,code:string)=>!!front(line,code)

export function viaductFronts(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number,f:number,labels:Labels,ground:(d:number,x:number)=>number){
  const c=b.course,row=front(c.line.code,st.stop.code)
  if(!row)return
  const side=c.dir*c.layoutSign(st.d),half=(z-a)/2,mid=(a+z)/2
  if(row.outer){
    const loop=sidingAt(c,st.d)
    lo=loop-3.2;hi=gapAt(c,st.d)-loop+3.2
  }
  for(const s of [-1,1]){
    // Mirror the plan with the running direction so that both trains see
    // the same building.
    const x=(v:number)=>(s<0?lo:hi)+s*v,d=(u:number)=>mid+c.dir*u
    const depth=(u:number,v:number)=>ground(d(u),x(v))
    const pen:Pen={
      half,floor:f,s,ground:depth,
      box(key,u,v,y,along,deep,high,color){b.box(key,d(u),x(v),y,deep,high,along,color)},
      stand(key,u,v,low,high,along,deep,color){
        const base=depth(u,v)
        if(high<=low)return
        // Carry the foot into sloping ground.
        const foot=low>0?low:low-.5
        b.box(key,d(u),x(v),base+(foot+high)/2,deep,high-foot,along,color)
      },
      band(from,to,line,color,key='base'){
        const row=line.map(([v,y]):ProfilePoint=>[x(v),y])
        b.sweep(key,Math.min(d(from),d(to)),Math.max(d(from),d(to)),row,color,2,8)
      },
      rod(p,q,r,color){b.rod('base',b.coord(d(p[0]),x(p[1]),p[2]),b.coord(d(q[0]),x(q[1]),q[2]),r,color,r<.1?1.8*r:0)},
      quad(color,...points){
        const [e,g,h,k=h]=points.map(([u,v,y])=>b.coord(d(u),x(v),y))
        b.quad('base',e,g,h,k,color,2)
      },
      column(u,v,r,top,color){
        const base=depth(u,v)-.4
        b.pole('base',d(u),x(v),(base+top)/2,r,top-base,color)
      },
      sign(key,u,v,y,w,h){b.face(key,d(u),x(v),y,w,h,s*HALF)}
    }
    row.draw(pen,labels,s===side)
  }
}
