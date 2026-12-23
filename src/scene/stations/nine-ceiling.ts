import {PI,type Batch} from '../geometry.ts'

type Room={left:number,right:number,a:number,z:number,gate:number,y:number,top:number,/** The tactile path through the gates. */lane:number}
type Skip=(d:number,x:number)=>boolean

/** Flat ring or disc round (d,x) at height h. */
function annulus(b:Batch,key:string,d:number,x:number,h:number,inner:number,outer:number,color:number,n=32){
  const p=(i:number,r:number)=>b.coord(d+Math.cos(i*2*PI/n)*r,x+Math.sin(i*2*PI/n)*r,h)
  for(let i=0;i<n;i++)b.quad(key,p(i,inner),p(i,outer),p(i+1,outer),p(i+1,inner),color)
}
/** Small flat disc of sixteen sides, cut into strips so that it takes fewer triangles than a fan. */
export function disc(b:Batch,key:string,d:number,x:number,h:number,r:number,color:number){
  const p=(i:number)=>b.coord(d+Math.cos(i*PI/8)*r,x+Math.sin(i*PI/8)*r,h)
  for(let i=0;i<8;i++)b.quad(key,p(-i),p(i),p(i+1),p(-i-1),color)
}
/** Upright band round (d,x). */
function hoop(b:Batch,key:string,d:number,x:number,low:number,high:number,r:number,color:number,n=32){
  const p=(i:number,h:number)=>b.coord(d+Math.cos(i*2*PI/n)*r,x+Math.sin(i*2*PI/n)*r,h)
  for(let i=0;i<n;i++)b.quad(key,p(i,low),p(i+1,low),p(i+1,high),p(i,high),color)
}

// Ticket halls of Line 9 with a ceiling of their own. Sizes and places are
// estimated from the columns. Returns where the ordinary lamps are left out.
export function nineCeiling(b:Batch,id:string,{left,right,a,z,gate,y,top,lane}:Room):Skip|undefined{
  const mid=(left+right)/2,wide=right-left
  if(id==='928'){
    // Samseong Jungang: bright bars cross each other in a long tray between
    // two pale beams. Photos 18715, 32338 and 33800.
    const half=Math.min(2.6,wide*.26),p=a+1,q=z-1
    for(const s of [-1,1])b.sweep('base',p,q,[[mid+s*half,top],[mid+s*half,top-.16],[mid+s*(half+.34),top-.16],[mid+s*(half+.34),top]],0xe9e9e5)
    for(let i=0,d=p+.9;d<q-1.2;d+=1.25,i++){
      const slant=(i%2?-1:1)*(.55+.35*(i%3)/2),len=Math.hypot(half*2-.1,slant*2)
      b.box('lamp',d,mid,top-.05-.012*(i%2),len,.03,.16,0xf0f5ff,Math.atan2(slant,half))
      if(i%4===1)b.box('lamp',d+.5,mid,top-.075,half*2,.03,.07,0xf0f5ff)
    }
    return (_,x)=>Math.abs(x-mid)<half+.5
  }
  if(id==='929'||id==='934'){
    // Bongeunsa and Songpanaru: a wide ring of light over a dark ring in the
    // floor. Photos 19279, 28159 and 39197, and 19276 and 30180.
    const r=Math.min(4.1,wide/2-.5,(z-gate)/2-.6),d=(gate+z)/2+.4,temple=id==='929'
    if(r<1.6)return undefined
    const h=top-.2,belt=temple?.75:.5
    annulus(b,'strip',d,mid,h,r-belt,r-.08,0xf3f7fb)
    hoop(b,'light',d,mid,h-.02,top,r,0xdfe0dc);hoop(b,'light',d,mid,h-.02,top,r-belt-.06,0xc9cac7)
    annulus(b,'light',d,mid,h-.02,r-.08,r,0xe6e7e3);annulus(b,'light',d,mid,h-.02,r-belt-.06,r-belt,0xe6e7e3)
    // The ring is divided into short panes, and a smaller light sits inside it.
    for(let i=0;i<48;i++){
      const t=i*2*PI/48,e=(k:number)=>b.coord(d+Math.cos(t)*k,mid+Math.sin(t)*k,h-.006)
      b.rod('base',e(r-belt),e(r-.08),.008,0x9a9d9e)
    }
    annulus(b,'strip',d,mid,top-.02,0,r*.36,0xeef3f8,24);hoop(b,'light',d,mid,top-.1,top,r*.36,0xd9dad6,24)
    const floor=y+.012
    annulus(b,'paint',d,mid,floor,r-.25,r+.3,temple?0x34373b:0x3f4246)
    if(temple)for(const s of [-1,1])b.box('paint',d+s*(r*.62),mid,floor-.004,.34,.008,r*.72,0x34373b)
    else annulus(b,'paint',d,mid,floor-.002,0,r-.25,0x74645a)
    if(temple){
      // A polished steel figure stands inside. Its shape here is our own.
      const x=mid-r*.45,n=12,m=20
      const p=(i:number,t:number)=>{
        const k=(.07+.25*Math.sin(PI*Math.min(1,t*1.04))**.8)*(1-.3*Math.sin(t*10)),a=i*2*PI/n,c=Math.cos(a)*k,e=Math.sin(a)*k*.55,turn=t*2.2
        return b.coord(d+c*Math.cos(turn)-e*Math.sin(turn)+.06*Math.sin(t*7),x+c*Math.sin(turn)+e*Math.cos(turn),y+.02+2.15*t)
      }
      for(let j=0;j<m;j++)for(let i=0;i<n;i++)b.quad('steel',p(i,j/m),p(i+1,j/m),p(i+1,(j+1)/m),p(i,(j+1)/m),0xd9dde0)
    }
    return (u,x)=>Math.hypot(u-d,x-mid)<r+.5
  }
  if(id==='904'){
    // Sinbanghwa: small round lamps all over the ceiling. Photos 30255, 30256
    // and 39348. Their spacing is an estimate.
    const n=Math.round(wide/1.9),m=Math.round((z-a)/2)
    for(let i=0;i<m;i++)for(let k=0;k<n;k++)disc(b,'lamp',a+(z-a)*(i+.5)/m,left+wide*(k+.5+(i%2?.2:-.2))/n,top-.012,.13,0xf4f7ff)
    return ()=>true
  }
  if(id==='915'){
    // Yeouido: rows of glowing discs in a shallow tray over the columns.
    // Photo 40986. The size of the discs is an estimate.
    const half=Math.min(1.9,wide*.2),p=gate+2.6,q=z-2.6,n=Math.round(half*2/.5),m=Math.round((q-p)/.5)
    for(const s of [-1,1])b.sweep('base',p-.2,q+.2,[[mid+s*half,top],[mid+s*half,top-.12],[mid+s*(half+.12),top-.12],[mid+s*(half+.12),top]],0xe2e2de)
    for(let i=0;i<m;i++)for(let k=0;k<n;k++)disc(b,'strip',p+(q-p)*(i+.5)/m,mid-half+half*2*(k+.5)/n,top-.012,.17,0xf1f5f8)
    return (d,x)=>d>p-.6&&d<q+.6&&Math.abs(x-mid)<half+.5
  }
  if(id==='926'){
    // Eonju: a round light with thin ribs hugs one column, over pale
    // rings in the floor. Photos 25031, 25232 and 34756.
    const d=gate+10.9,x=left+wide*.34,r=Math.min(2.7,x-left-.6,z-d-.4)
    if(r<1.6)return undefined
    annulus(b,'strip',d,x,top-.03,.5,r-.1,0xe9f4f6)
    hoop(b,'light',d,x,top-.2,top,r,0xd5d7d5);annulus(b,'light',d,x,top-.2,r-.1,r,0xe4e6e3);hoop(b,'light',d,x,top-.2,top,r-.1,0xeef0ee)
    for(let i=0;i<32;i++){
      const t=i*2*PI/32,e=(k:number)=>b.coord(d+Math.cos(t)*k,x+Math.sin(t)*k,top-.045)
      b.rod('base',e(.55),e(r-.1),.012,0xaebcbf)
    }
    for(const k of [1.25,r-.35])annulus(b,'paint',d,x,y+.012,k-.13,k+.13,0xdadad4)
    return (u,v)=>Math.hypot(u-d,v-x)<r+.4
  }
  if(id==='932'){
    // Seokchon Gobun: a night sky with small stars over the great bed, inside
    // a lit cove. Photos 19275, 30186 and 39168.
    const {d,x,long,half}=islet(left,lane,gate,z),n=36,h=top-.03
    const p=(i:number,k:number,v=h)=>b.coord(d+Math.cos(i*2*PI/n)*(long+k),x+Math.sin(i*2*PI/n)*(half+k),v)
    for(let i=0;i<n;i++){
      b.quad('paint',p(i,0),p(i+1,0),b.coord(d,x,h),b.coord(d,x,h),0x2b2529)
      b.quad('light',p(i,0,top-.16),p(i+1,0,top-.16),p(i+1,0,top),p(i,0,top),0x4a4246)
      b.quad('light',p(i,0,top-.16),p(i,.12,top-.16),p(i+1,.12,top-.16),p(i+1,0,top-.16),0xe6e7e3)
      b.quad('strip',p(i,.12,top-.05),p(i,.42,top-.02),p(i+1,.42,top-.02),p(i+1,.12,top-.05),0xf3f7fb)
    }
    for(let i=0;i<90;i++){
      const t=i*2.39996,k=Math.sqrt((i+.5)/90)*.95,size=i%7?.02:.036
      b.box('strip',d+Math.cos(t)*k*long,x+Math.sin(t)*k*half,h-.008,size,.004,size,0xf4f7ff)
    }
    return (u,v)=>((u-d)/(long+.7))**2+((v-x)/(half+.7))**2<1
  }
  if(id==='911'){
    // Sinmokdong: a round skylight between two columns, with a ring of dark
    // stone and scattered strokes on the floor below. Photo 39293.
    const {d,x}=skylit(left,wide,gate)
    annulus(b,'strip',d,x,top-.012,0,2.7,0xf4f9ff,36);hoop(b,'light',d,x,top-.16,top,2.75,0xd9dad8,36)
    annulus(b,'light',d,x,top-.16,2.7,2.95,0xe4e5e2,36);hoop(b,'light',d,x,top-.16,top,2.95,0xb4b6b5,36)
    annulus(b,'base',d,x,y+.006,3.3,3.62,0x34363a,36)
    for(let i=0;i<9;i++){
      const t=i*2.39996,k=.5+1.9*((i*5)%9)/9
      b.box('base',d+Math.cos(t)*k,x+Math.sin(t)*k,y+.004,.07,.006,.5+.3*(i%3),0x3a3c40,t*1.7)
    }
    return (u,v)=>Math.hypot(u-d,v-x)<3.5
  }
  if(id==='930'){
    // Sports Complex: round wells of light between small downlights.
    // Photos 43149, 32330 and 25938.
    const rows=Math.max(2,Math.round(wide/5.2))
    for(let i=0,d=a+1.6;d<z-1;d+=3.4,i++)for(let j=0;j<rows;j++){
      const x=left+wide*(j+.5)/rows
      annulus(b,'strip',d,x,top-.012,0,.5,0xf3f7fb,20);hoop(b,'light',d,x,top-.07,top,.56,0xc9ccca,20);annulus(b,'light',d,x,top-.07,.5,.56,0xe9eae7,20)
      if(j<rows-1)b.box('lamp',d+1.7,x+wide/rows/2-.02*(i%2),top-.012,.16,.02,.16,0xfffaf0)
    }
    return ()=>true
  }
  if(id==='935'){
    // Hanseong Baekje: a timber grid under warm square lights, set in
    // staggered rows. Photos 19277, 24127 and 32304. The real mesh is finer.
    const pitch=.42,h=top-.05,cols=Math.round(wide/1.9),rows=Math.round((z-a-1)/1.7)
    for(let i=0;i<rows;i++)for(let j=0;j<cols-(i%2);j++){
      const d=a+.9+i*1.7,x=left+wide*(j+.5+(i%2)*.5)/cols,r=.36
      b.quad('lamp',b.coord(d-r,x-r,top-.012),b.coord(d-r,x+r,top-.012),b.coord(d+r,x+r,top-.012),b.coord(d+r,x-r,top-.012),0xffe6c4)
    }
    for(let x=left+pitch/2;x<right;x+=pitch)b.sweep('paint',a+.05,z-.05,[[x-.012,top-.01],[x-.012,h],[x+.012,h],[x+.012,top-.01]],0x9a7850)
    for(let d=a+pitch/2;d<z;d+=pitch)b.box('paint',d,mid,top-.03,wide-.02,.036,.022,0x8e6e49)
    return ()=>true
  }
  if(id==='920'){
    // Dongjak: the hall looks out on both sides through rows of tall windows
    // in pale frames, and no column stands in it. Photos 32357, 20901, 26532.
    const sill=y+.95,head=top-.3,n=Math.max(4,Math.round((z-a-1)/3)),step=(z-a-1)/n
    for(const [wall,s] of [[left,1],[right,-1]] as const)for(let i=0;i<n;i++){
      const d=a+.5+(i+.5)*step,half=step/2-.3,x=wall+s*.015
      b.quad('light',b.coord(d-half,x,sill),b.coord(d+half,x,sill),b.coord(d+half,x,head),b.coord(d-half,x,head),0xe3ebee)
      for(const k of [-1,-1/3,1/3,1])b.box('paint',d+k*half,wall+s*.03,(sill+head)/2,.06,head-sill,.06,0xc9cbc7)
      for(const v of [sill,sill+(head-sill)*.62,head])b.box('paint',d,wall+s*.03,v,.06,.06,half*2,0xc9cbc7)
      b.box('base',d,wall+s*.08,sill-.05,.16,.05,step,0xd8d8d3)
    }
  }
  if(id==='936'){
    // Olympic Park: thin pale hoops of three sizes hang
    // under the ceiling outside the gates. Photo 32621.
    const sizes=[1.35,.85,1.1],p=gate+3,q=z-2.4
    for(let i=0,d=p+.9;d<q;d+=1.75,i++)for(let k=0,x=left+1.7+(i%2)*1.1;x<right-1.6;x+=2.5,k++){
      const r=sizes[(i+k)%3],h=top-.3+.05*((i+k)%2)
      if(d+r>z-.2)continue
      annulus(b,'light',d,x,h,r-.13,r,0xe3e4ec,20);hoop(b,'light',d,x,h,h+.09,r,0xf0f0f4,20);hoop(b,'light',d,x,h,h+.09,r-.13,0xc9cad6,20)
      for(const s of [-1,1])b.rod('steel',b.coord(d,x+s*(r-.06),h+.09),b.coord(d,x+s*(r-.06),top),.006,0x9a9d9e)
    }
    return undefined
  }
  if(id==='937'){
    // Dunchon Oryun: pale sheets hang in waves across the hall under a dark
    // soffit with bare tubes. Photos 23957, 30176 and 32299.
    const n=Math.max(8,Math.round(wide/1.1))
    for(let i=0,d=a+.5;d<z-.3;d+=.85,i++){
      const at=(k:number)=>{
        const x=left+.05+(wide-.1)*k/n,t=x*.95+i*.55
        return {x,d:d+.16*Math.sin(x*.7+i*.3),low:top-.36-.13*Math.sin(t)}
      }
      for(let k=0;k<n;k++){
        const p=at(k),q=at(k+1)
        b.quad('light',b.coord(p.d,p.x,p.low),b.coord(q.d,q.x,q.low),b.coord(q.d+.1,q.x,top-.07),b.coord(p.d+.1,p.x,top-.07),i%2?0xe9e9e4:0xdddeda)
      }
    }
  }
  return undefined
}

/** Halls of Line 9 with windows along both walls, and so neither columns nor
 * an office beside the gates. */
export const nineClear=(id:string)=>id==='920'
/** Columns of rammed earth on a pale round foot at Hanseong Baekje: photo 32304. */
export function nineColumn(b:Batch,id:string,d:number,x:number,y:number,r:number,h:number){
  if(id!=='935')return
  b.pole('granite',d,x,y+.02,r+.34,.04,0xd9cbb4)
  for(let v=.32,i=0;v<h-.15;v+=.24+.07*(i%3),i++)b.pole('base',d,x,y+v,r+.004+.005*(i%2),.05+.03*(i%2),i%3?0x7d5f48:0x9c7c61)
}

/** Express Bus Terminal: a barrel vault of overlapping shells over the hall,
 * with a fat rounded cornice and a light behind it on both sides. Photos
 * 26162 and 28350. The height is an estimate held down by the ground above. */
export function nineVault(b:Batch,left:number,right:number,from:number,to:number,top:number,high:number){
  const n=18,mid=(left+right)/2,half=(right-left)/2-.75,foot=top+.62,rise=high-.06-foot
  const arch=(d:number,i:number,drop:number)=>{
    const t=PI*i/n
    return b.coord(d,mid-Math.cos(t)*(half-drop*.5),foot+Math.sin(t)**.86*(rise-drop))
  }
  const bays=Math.max(3,Math.round((to-from)/1.9)),step=(to-from)/bays
  for(let k=0;k<bays;k++){
    const u=from+k*step,v=u+step
    for(let i=0;i<n;i++){
      b.quad('base',arch(u,i,.5),arch(v,i,0),arch(v,i+1,0),arch(u,i+1,.5),0xd9d9d5)
      // The gap between two shells glows towards those who leave the gates.
      if(k<bays-1){
        b.quad('light',arch(v,i,.5),arch(v,i,.34),arch(v,i+1,.34),arch(v,i+1,.5),0xe9eae8)
        b.quad('strip',arch(v,i,.34),arch(v,i,0),arch(v,i+1,0),arch(v,i+1,.34),0xc9ced2)
      }
    }
  }
  for(const [x,s] of [[left,1],[right,-1]] as const){
    const round=Array.from({length:8},(_,i):[number,number]=>{const t=-PI/2+PI*i/7;return [x+s*(.42+.42*Math.cos(t)),top+.42+.42*Math.sin(t)]})
    b.sweep('base',from,to,[[x,top],...round,[x+s*.1,top+.84]],0xb9bcbd)
    for(let d=from+1.9;d<to-.3;d+=1.9)b.box('steel',d,x+s*.845,top+.42,.012,.5,.03,0x7d8386)
    b.sweep('strip',from+.1,to-.1,[[x+s*.3,top+.86],[x+s*.55,top+.86]],0xf2f8ff)
  }
}

type Spot=[number,number]
/** Low stone kerb round a bed of soil with palms and low plants. */
function bed(b:Batch,y:number,line:Spot[],plants:[number,number,number][],stone:number){
  const n=line.length,cd=line.reduce((s,p)=>s+p[0],0)/n,cx=line.reduce((s,p)=>s+p[1],0)/n
  const inner=line.map(([d,x]):Spot=>{const l=Math.hypot(d-cd,x-cx),k=Math.max(0,1-.2/l);return [cd+(d-cd)*k,cx+(x-cx)*k]})
  const at=([d,x]:Spot,h:number)=>b.coord(d,x,y+h)
  for(let i=0;i<n;i++){
    const j=(i+1)%n
    b.quad('base',at(line[i],0),at(line[j],0),at(line[j],.4),at(line[i],.4),stone)
    b.quad('base',at(line[i],.4),at(line[j],.4),at(inner[j],.4),at(inner[i],.4),stone)
    b.quad('base',at(inner[i],.33),at(inner[j],.33),b.coord(cd,cx,y+.36),b.coord(cd,cx,y+.36),0x4a3b2f)
  }
  plants.forEach(([d,x,h],i)=>plant(b,d,x,y+.34,h,i))
}
const greens=[0x3f6b34,0x4d7c3a,0x335a30,0x5b8a43]
/** Lady palm with fans of blades above one metre, a low bush below that. */
function plant(b:Batch,d:number,x:number,y:number,h:number,seed:number){
  const palm=h>1,stems=palm?5:1
  for(let s=0;s<stems;s++){
    const t=seed*1.7+s*2.4,reach=palm?.14+.05*(s%3):0,high=palm?h*(.55+.15*(s%4)):h*.12
    const sd=d+Math.cos(t)*reach,sx=x+Math.sin(t)*reach
    if(palm)b.rod('base',b.coord(sd,sx,y),b.coord(sd,sx,y+high),.014,0x5d5236)
    const blades=palm?11:12,span=palm?.34+h*.12:h*.75
    for(let i=0;i<blades;i++){
      const a=t+i*2*PI/blades,lift=(palm?.12:.55)+.3*((i*3+s)%4)/3,w=palm?.045:.07
      const c=Math.cos(a),e=Math.sin(a),p=(r:number,o:number,v:number)=>b.coord(sd+c*r-e*o,sx+e*r+c*o,y+high+v)
      b.quad('base',p(0,0,0),p(span*.5,w,span*lift*.7),p(span,0,span*(lift*.7-(palm?.55:.12))),p(span*.5,-w,span*lift*.7),greens[(i+s+seed)%4])
    }
  }
}
/** Oval left of the tactile path, clear of the machines on the wall. */
function islet(left:number,lane:number,gate:number,z:number){
  const from=left+1.75,to=lane-1.25
  return {d:(gate+4.7+z-4.3)/2,x:(from+to)/2,long:(z-4.3-gate-4.7)/2,half:Math.max(1.2,Math.min(3.4,(to-from)/2))}
}
/** Leaves crowding over a wall across the end of the hall. */
function greenWall(b:Batch,d:number,l:number,r:number,low:number,high:number){
  const n=Math.floor((r-l)*(high-low)*17)
  for(let i=0;i<n;i++){
    const x=l+(i*.61803%1)*(r-l),h=low+(i*.75488%1)*(high-low),size=.1+.09*((i*7)%5)/4,t=i*1.9,out=.05+.13*((i*3)%4)/3
    const p=(k:number,o:number,e:number)=>b.coord(d-out-e,x+Math.cos(t)*k-Math.sin(t)*o,h+Math.sin(t)*k+Math.cos(t)*o)
    b.quad('base',p(-size,0,0),p(0,size*.45,.03),p(size,0,.05),p(0,-size*.45,.03),[0x4a7a35,0x6b8f3a,0x37612d,0x8a9a3e,0x2f5530][i%5])
  }
}
/** Middle of the skylight of Sinmokdong, between two columns of one row. */
const skylit=(left:number,wide:number,gate:number)=>({d:gate+7.4,x:left+Math.min(4.1,wide*.24)})
/** Timber lid on blocks of pale stone. */
function stoneBench(b:Batch,d:number,x:number,y:number,long:number,blocks:number,yaw=0){
  const c=Math.cos(yaw),e=Math.sin(yaw)
  for(let i=0;i<blocks;i++){
    const u=blocks>1?(i/(blocks-1)-.5)*(long-.34):0
    b.box('base',d+c*u,x+e*u,y+.19,.42,.38,blocks>1?.3:long-.04,0xb1b0aa,-yaw)
  }
  b.box('base',d,x,y+.41,.48,.06,long,0xb9824c,-yaw)
}
/** Planted beds in the halls of Line 9. The lane is the tactile path. */
export function nineBeds(b:Batch,id:string,{left,right,z,gate,y,top,lane}:Room,mouth:number){
  if(id==='932'){
    // Seokchon Gobun: a great oval bed with small trees and red flowers.
    const {d,x,long,half}=islet(left,lane,gate,z),n=22,line=Array.from({length:n},(_,i):Spot=>[d+Math.cos(i*2*PI/n)*(long-.35),x+Math.sin(i*2*PI/n)*(half-.35)])
    const plants=Array.from({length:26},(_,i):[number,number,number]=>{
      const t=i*2.39996,k=Math.sqrt((i+.5)/26)*.78
      return [d+Math.cos(t)*k*long,x+Math.sin(t)*k*half,i%4===0?1.9:i%4===1?1.3:.6]
    })
    bed(b,y,line,plants,0xc9c7c1)
    for(let i=0;i<40;i++){
      const t=i*2*PI/40,k=.72+.05*(i%3)
      if(i%5>1)b.box('base',d+Math.cos(t)*k*(long-.35),x+Math.sin(t)*k*(half-.35),y+.4+.04*(i%2),.13,.1,.13,0xb8322f,t)
    }
  }
  if(id==='911'){
    const {d,x}=skylit(left,right-left,gate)
    for(const t of [55,125,235,305].map(t=>t*PI/180))stoneBench(b,d+Math.cos(t)*2.35,x+Math.sin(t)*2.35,y,1.25,2,t+PI/2)
  }
  if(id==='904'){
    // Sinbanghwa: long benches between the columns. Photo 39348.
    const x=left+Math.min(4.1,(right-left)*.24)
    for(const [u,v] of [[6.2,-1.7],[8.6,-1.7],[7.4,0],[7.4,1.7]])if(x+v<lane-.9)stoneBench(b,gate+u,x+v,y,1.7,3)
  }
  if(id==='912'){
    // Seonyudo: single stone cubes in two rows by the end wall. Photo 39285.
    const n=Math.min(5,Math.floor((mouth-1.7-left-.6)/.95))
    for(let i=0;i<n;i++)for(const u of [.55,1.45])stoneBench(b,z-u,left+.9+i*.95,y,.5,1)
  }
  if(id==='916'||id==='915'){
    // Saetgang: a wall of small tiles in ink greys, with two timber benches on
    // stone blocks before it. The picture is our own. Photo 35061.
    // Yeouido: chipped tiles, a black hill under a pale sky. Photo 40892.
    const l=left+.3,r=mouth-1.9,low=y+(id==='916'?.95:.3),high=top-.12,d=z-.03
    if(r-l<2)return
    const fine=id==='916'?1:.6,n=Math.round((r-l)/.2/fine),m=Math.round((high-low)/.17/fine),w=(r-l)/n,h=(high-low)/m
    b.quad('paint',b.coord(d,l,low),b.coord(d,l,high),b.coord(d,r,high),b.coord(d,r,low),id==='916'?0x34373a:0xc3c4bf)
    const tone=(i:number,j:number)=>{
      const u=i*w,v=j*h,k=Math.sin(u*1.15+Math.sin(v*2.1)*1.1)+.8*Math.sin(v*2.7-u*.6+1.3)+.35*Math.sin(u*4.1+v*3.3)
      if(id==='916')return k>1.25?0xc9c8c2:k>.75?0x8f9191:k>.1?0x5b5e61:k>-.7?0x44474a:0
      const hill=.95-.32*(u-1.1)**2+.1*Math.sin(u*5)
      if(v<Math.max(.2,hill))return (i*7+j*5)%9?0x25282b:0x3d4144
      if(v<hill+.3)return 0xe4e4de
      return k>1.1?0x7f8385:k>.5?0x9fa2a2:(i*5+j*3)%7===0?0xd6d6d0:0
    }
    for(let j=0;j<m;j++)for(let i=0;i<n;){
      const c=tone(i,j);let e=i+1
      while(e<n&&tone(e,j)===c)e++
      if(c)b.quad('paint',b.coord(d-.008,l+i*w,low+j*h),b.coord(d-.008,l+i*w,low+j*h+h),b.coord(d-.008,l+e*w,low+j*h+h),b.coord(d-.008,l+e*w,low+j*h),c)
      i=e
    }
    if(id==='915')return
    for(const k of [.27,.73]){
      const x=l+(r-l)*k,half=Math.min(.8,(r-l)*.2)
      for(const o of [-.8,0,.8])b.box('base',z-.42,x+o*half,y+.18,.2,.36,.4,0xa5a49f)
      b.box('base',z-.42,x,y+.4,half*2,.07,.46,0xb3814f)
    }
  }
  if(id==='930'){
    // Sports Complex: a stepped granite bed with a winding front, and a screen
    // of green and white metal stems with blue flowers. Photo 43161.
    const l=left+.3,r=mouth-1.7,w=r-l,n=14
    if(w<2)return
    const x=(i:number)=>l+w*i/n,front=(i:number,k:number)=>z-1.35-.3*Math.sin(i/n*2*PI+.6)-k
    const p=(i:number,k:number,h:number)=>b.coord(front(i,k),x(i),y+h),back=(i:number,h:number)=>b.coord(z-.03,x(i),y+h)
    for(let i=0;i<n;i++){
      const j=i+1
      b.quad('granite',p(i,.42,0),p(j,.42,0),p(j,.42,.4),p(i,.42,.4),0xb7b4ad)
      b.quad('granite',p(i,.42,.4),p(j,.42,.4),p(j,0,.4),p(i,0,.4),0xc9c6bf)
      b.quad('granite',p(i,0,.4),p(j,0,.4),p(j,0,.78),p(i,0,.78),0xb7b4ad)
      b.quad('granite',p(i,0,.78),p(j,0,.78),p(j,-.2,.78),p(i,-.2,.78),0xc9c6bf)
      b.quad('base',p(i,-.2,.72),p(j,-.2,.72),back(j,.74),back(i,.74),0x4a3b2f)
    }
    b.quad('granite',p(n,.42,0),back(n,0),back(n,.4),p(n,.42,.4),0xb7b4ad)
    b.quad('granite',p(n,0,.4),back(n,.4),back(n,.78),p(n,0,.78),0xb7b4ad)
    const stems=Math.floor(w*.66/.065),high=Math.min(2.75,top-y-.35)
    for(let i=0;i<stems;i++){
      const u=l+.12+i*.065,c=[0x3f8a3c,0xe6e8e4,0x2f6f35,0xcfd4d0][i*3%4],d=z-.14-.05*(i%3),tall=.76+(high-.76)*(.8+.2*Math.sin(i*2.3))
      const at=(k:number)=>b.coord(d,Math.max(l+.02,u+.07*Math.sin(k*4.2+i*1.9)),y+.72+(tall-.72)*k)
      for(let k=0;k<4;k++)b.rod('paint',at(k/4),at(k/4+.25),.026-.004*k,c)
      if(i%6===1)for(let k=0;k<4;k++)b.box('paint',d-.05,u+.05*Math.cos(k*1.6),y+tall-.05+.05*Math.sin(k*1.6),.09,.05,.03,0x2349a8,0,k*.8)
    }
    for(let i=0;i<9;i++)plant(b,z-.55-.12*(i%2),l+.3+(w-.6)*i/8,y+.74,i<6?.42:.8,i)
  }
  if(id==='931'||id==='933'){
    // Samjeon: a long bed before a wall of dark split stone. Photo 39176.
    // Seokchon has paler courses. Photo 44595.
    const l=left+.45,r=mouth-1.9,d=z-1.35
    if(r-l<2)return
    b.quad('granite',b.coord(z-.03,l,y+.4),b.coord(z-.03,l,top-.45),b.coord(z-.03,r,top-.45),b.coord(z-.03,r,y+.4),id==='933'?0x7d807f:0x3b4048)
    for(let h=y+.62;h<top-.5;h+=.24)b.box('base',z-.036,(l+r)/2,h,r-l,.012,.012,0x272b31)
    const m=(l+r)/2
    b.box('wall-panel',z-.35,m,(y+top)/2,1.05,top-y,.7,0xdcdcd7)
    bed(b,y,[[d,l],[d,r],[z-.04,r],[z-.04,l]],[-.42,-.3,-.19,.19,.29,.4].map((k,i)=>[z-.65,m+(r-l)*k,i%3===1?.7:1.75-.2*(i%2)]),0xb9b6ae)
  }
  if(id==='937'){
    // Dunchon Oryun: climbing plants cover the stone behind a low bed. Photo 39126.
    const l=left+.45,r=mouth-1.9,d=z-1.25
    if(r-l<2)return
    b.quad('granite',b.coord(z-.03,l,y+.3),b.coord(z-.03,l,top-.4),b.coord(z-.03,r,top-.4),b.coord(z-.03,r,y+.3),0x6f7270)
    greenWall(b,z-.03,l+.1,r-.1,y+.6,top-.45)
    bed(b,y,[[d,l],[d,r],[z-.04,r],[z-.04,l]],Array.from({length:7},(_,i):[number,number,number]=>[z-.6,l+(r-l)*(i+.5)/7,i%2?.6:.85]),0xd2d1cb)
    // Round brown pots stand about the floor nearby. Photo 46957.
    for(let i=0;i<6;i++){
      const u=gate+5.4+Math.floor(i/2)*2.1+i%2*.8,x=left+2.1+i%2*.95
      b.pole('base',u,x,y+.2,.3,.4,0x5a3a2e);b.pole('base',u,x,y+.405,.25,.02,0x3a3128)
    }
  }
  if(id==='938'||id==='919'){
    // Heukseok keeps shrubs behind a dark kerb. Photo 47165.
    // VHS Medical Center: a long bed with a curved kerb and tall palms by the
    // way to the exits. Photos 39116 and 30173.
    const column=left+(right-left)*.34,x=(column+lane+.3)/2,half=Math.min(1.45,(lane-column-1.2)/2)
    if(half<.6)return
    const p=gate+4.6,q=z-4,line:Spot[]=[],n=9
    for(const side of [1,-1])for(let i=0;i<=n;i++){
      const k=side>0?i/n:1-i/n,round=Math.sqrt(Math.max(0,1-(2*k-1)**6))
      line.push([p+(q-p)*k,x+side*half*round*(.8+.2*Math.sin(k*2*PI+(side>0?0:.9)))])
    }
    const plants:[number,number,number][]=[]
    for(let i=0,d=p+.8;d<q-.5;d+=.75,i++)plants.push([d,x+(i%2?-1:1)*half*.36,i%3===0?2-.3*(i%2):i%3===1?.75:1.35])
    bed(b,y,line,plants,id==='919'?0x55575a:0xcfcdc6)
  }
  if(id==='926'){
    // A bed follows the wall behind the round light. Photo 25031.
    const x=left+(right-left)*.34,c=gate+10.9,r=x-left-1.35,line:Spot[]=[]
    for(let i=0;i<=8;i++){const t=-.1+i*.13;line.push([c+Math.sin(t)*r+.4,x-Math.cos(t)*r])}
    line.push([line[8][0],left+.06],[line[0][0],left+.06])
    const plants:[number,number,number][]=[]
    for(let i=0;i<6;i++)plants.push([c+.9+i*.62,left+.7,i%2?.6:.82])
    bed(b,y,line,plants,0xd2d1cb)
  }
}
