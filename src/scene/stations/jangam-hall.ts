import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import type {signs} from '../signs.ts'

type Labels=ReturnType<typeof signs>

/** OSM outline of the gabled building at exit 1, drawn below instead. */
export const jangamFootprint=(x:number,z:number)=>x===6680&&z===-14887

/** Quarter-metre tile joints over a flat wall, two triangles each. */
export function tiles(b:Batch,at:(u:number,y:number)=>ReturnType<Batch['coord']>,u0:number,u1:number,y0:number,y1:number,size=.25){
  const strip=(a:number,c:number,d:number,e:number)=>b.quad('base',at(a,c),at(d,c),at(d,e),at(a,e),0x8d716b)
  for(let i=1;i<(u1-u0)/size;i++)strip(u0+i*size-.005,y0,u0+i*size+.005,y1)
  for(let i=1;i<(y1-y0)/size;i++)strip(u0,y0+i*size-.005,u1,y0+i*size+.005)
}

const pink=0xdcc9c6,trim=0x9b7a66,frame=0x2c4642,pane=0x1f4b45,green=0x3f9a83,rail=0xc9cec9,panel=0xa9adb0,pale=0xbfc3c5

/** Range of the platform fence left open for the hall, along the platform. */
export const jangamHallSpan=[-29.5,-5.5] as const
export const jangamExit=[-26.8,-20.4] as const

// t runs towards Dobongsan and x away from the running road, behind the
// platform, to the left when facing Dobongsan. The mapped siding passes 19 to 26 m behind the track, between
// the pink-tiled hall on the platform and the mapped 28 by 15 m building.
// Commons JangAm-station-building and the October 2026 visit show the hall
// entrance facing away from Dobongsan, a stair up to a green-glass footbridge
// and the lift beside the front of the gabled building. Hall size and all heights are estimated.
export function jangamHall(b:Batch,st:Platform,back:number,f:number,ground:number,labels:Labels){
  const s=b.course.dir,at=(t:number)=>st.d+t*s
  const box=(key:string,t0:number,t1:number,x0:number,x1:number,y0:number,y1:number,color:number)=>
    b.box(key,at((t0+t1)/2),s*(x0+x1)/2,(y0+y1)/2,x1-x0,y1-y0,t1-t0,color)
  const p=(t:number,x:number,y:number)=>b.coord(at(t),s*x,y)
  const [near,far]=jangamHallSpan,inner=Math.abs(back)+.16,outer=15.4,top=f+5.5,upper=10.9
  const facing=s>0?0:Math.PI
  // Distance out from the entrance front, which looks away from Dobongsan.
  const out=(v:number)=>near-v

  // Single-storey hall with a parapet and the set-back office above it.
  // The wall is split at the platform opening.
  const wall=inner+.3
  box('base',near,far,wall,outer,ground-.4,top,pink)
  for(const [u,v] of [[near,jangamExit[0]],[jangamExit[1],far]])box('base',u,v,inner,wall,ground-.4,top,pink)
  box('base',jangamExit[0],jangamExit[1],inner,wall,f+2.75,top,pink)
  box('base',jangamExit[0],jangamExit[1],wall-.06,wall-.02,f,f+2.75,0x343d3d)
  box('base',near-.1,far+.1,inner-.02,outer+.1,top-.02,top+.3,trim)
  box('base',near+.25,far-.25,upper,outer-.25,top+.28,top+.34,0xa7aaa4)
  box('base',near+1.6,far-1.2,inner+.35,upper,top+.2,top+3.5,pink)
  box('base',near+1.5,far-1.1,inner+.25,upper+.1,top+3.48,top+3.72,trim)
  const plane=(t:number)=>(u:number,y:number)=>p(t,u,y),side=(x:number)=>(u:number,y:number)=>p(u,x,y)
  tiles(b,plane(near-.004),inner,outer,f,top)
  tiles(b,plane(near+1.596),inner+.35,upper,top+.3,top+3.5)
  tiles(b,plane(far+.004),inner,outer,f,top)
  for(const x of [inner+2.2,inner+5.6]){
    box('base',far-.02,far+.03,x-1,x+1,f+.9,f+2.7,trim)
    box('paint',far-.02,far+.05,x-.86,x+.86,f+1.04,f+2.56,pane)
    box('base',far-.02,far+.08,x-.03,x+.03,f+1.04,f+2.56,frame)
  }
  tiles(b,side(outer+.004),near,far,f,top)
  tiles(b,side(upper+.004),near+1.6,far-1.2,top+.3,top+3.5)
  tiles(b,side(inner-.004),jangamExit[1],far,f,f+3.7)
  tiles(b,side(inner-.004),near,jangamExit[0],f,f+3.7)
  const window=(end:boolean,c:number,w:number,low:number,high:number,plane:number)=>{
    const put=(key:string,a:number,z:number,y0:number,y1:number,proud:number,color:number)=>end?
      box(key,plane-proud,plane+.02,a,z,y0,y1,color):box(key,a,z,plane-.02,plane+proud,y0,y1,color)
    put('base',c-w/2-.16,c+w/2+.16,low-.12,high+.16,.03,trim)
    put('paint',c-w/2,c+w/2,low,high,.05,pane)
    for(const k of [-1,0,1])put('base',c+k*(w/2-.03)-.03,c+k*(w/2-.03)+.03,low,high,.08,frame)
    for(let y=low;y<=high+.01;y+=(high-low)/3)put('base',c-w/2,c+w/2,y-.025,y+.025,.08,frame)
  }
  for(const x of [upper-4.6,upper-1.7])window(true,x,1.6,top+.95,top+2.8,near+1.6)
  for(const t of [near+3,near+4.7,near+6.4,far-4])window(false,t,.8,top+.95,top+2.8,upper)
  for(let i=0;i<9;i++)window(false,near+1.7+i*2.55,.82,f+.75,f+3.35,outer)
  for(const x of [inner+1.7,inner+4.8])window(true,x,1.6,f+.6,f+3.1,near)
  // Recessed glass doors and the green name board on the side of the siding.
  const door=outer-2.65
  box('base',out(.08),out(-.02),door-2,door+2,f,f+3.2,frame)
  box('paint',out(.1),out(.06),door-1.9,door+1.9,f+.06,f+3.1,pane)
  for(let i=0;i<=4;i++)box('steel',out(.14),out(.09),door-1.93+i*.94,door-1.87+i*.94,f,f+3.1,rail)
  box('steel',out(.14),out(.09),door-1.9,door+1.9,f+2.26,f+2.35,rail)
  box('cement',out(.62),out(-.02),door-2.35,door+2.35,f+3.2,f+4.15,0xb9b2a8)
  b.face(labels.exterior,at(out(.65)),s*door,f+3.67,4.2,.79,facing)

  // Entrance landing and the stair up to the footbridge.
  const plaza=out(5.6),foot=out(17.2),x0=door-1.9,x1=door+1.9,deck=7.35
  box('cement',plaza,near,inner+1.2,outer,ground-.4,f,0xa9a89f)
  for(const y of [.45,1.05])box('steel',plaza,near,inner+1.2,inner+1.25,f+y,f+y+.05,rail)
  const steps=34,rise=(t:number)=>f+(deck-f)*(t-plaza)/(foot-plaza)
  for(let i=0;i<steps;i++){
    const t=plaza+(i+.5)*(foot-plaza)/steps
    b.box('cement',at(t),s*door,rise(t)-.09,x1-x0-.1,.18,(plaza-foot)/steps+.03,0xc3c1b8)
  }
  flight(b,p,plaza,foot,x0,x1,rise)
  const land=foot-3.4,cross=30.2
  gallery(box,x0,cross,land,foot,deck)
  // Clear the siding, whose centre is 16 to 17 m from the running road here.
  for(const x of [x0+.6,22,cross-.6])box('cement',foot-2.1,foot-1.3,x-.4,x+.4,ground-.5,deck-.4,0xb4b3aa)

  // Lift shaft and the stair down to the road beside the gabled building.
  const lift=cross+1.35
  box('glass',foot-2.9,foot-.2,cross,cross+2.7,ground,deck+3.9,green)
  for(const x of [cross,cross+2.7])for(const t of [foot-2.9,foot-.2])box('base',t-.08,t+.08,x-.08,x+.08,ground,deck+4,rail)
  for(let y=ground+1.7;y<deck+4;y+=1.9)for(const t of [foot-2.9,foot-.2])box('base',t-.04,t+.04,cross,cross+2.7,y-.05,y+.05,rail)
  box('base',foot-3.1,foot,cross-.2,cross+2.9,deck+3.9,deck+4.12,0x8d9694)
  box('paint',foot-2.96,foot-2.89,lift-.7,lift+.7,ground+.1,ground+2.2,0x9fa5a5)
  const end=land-12.4,down=(t:number)=>deck-(deck-ground)*(t-land)/(end-land)
  const l=cross-3.4,r=cross
  for(let i=0;i<40;i++){
    const t=land+(i+.5)*(end-land)/40
    b.box('cement',at(t),s*(l+r)/2,down(t)-.09,r-l-.1,.18,(land-end)/40+.03,0xc3c1b8)
  }
  flight(b,p,land,end,l,r,down)
  gabled(b,box,p,ground,labels,at,s,facing)
}

type Box=(key:string,t0:number,t1:number,x0:number,x1:number,y0:number,y1:number,color:number)=>void
type Point=(t:number,x:number,y:number)=>ReturnType<Batch['coord']>

/** Green-glass sides and a flat roof over one straight flight. */
function flight(b:Batch,p:Point,from:number,to:number,x0:number,x1:number,y:(t:number)=>number){
  const strip=(key:string,x:number,low:number,high:number,color:number)=>
    b.quad(key,p(from,x,y(from)+low),p(to,x,y(to)+low),p(to,x,y(to)+high),p(from,x,y(from)+high),color)
  for(const x of [x0,x1]){
    strip('base',x,-.55,.18,0xc7c8b4)
    strip('glass',x,.18,2.55,green)
    for(const h of [.95,1.75,2.55])b.rod('base',p(from,x,y(from)+h),p(to,x,y(to)+h),.045,rail,.09)
    for(let i=0;i<=6;i++){
      const t=from+(to-from)*i/6
      b.rod('base',p(t,x,y(t)-.1),p(t,x,y(t)+2.6),.045,rail,.09)
    }
  }
  for(const [h,color] of [[-.55,0x8f918a],[2.62,0xb6bcb8]])
    b.quad('base',p(from,x0,y(from)+h),p(to,x0,y(to)+h),p(to,x1,y(to)+h),p(from,x1,y(from)+h),color)
}

function gallery(box:Box,x0:number,x1:number,t0:number,t1:number,y:number){
  box('cement',t0,t1,x0,x1,y-.5,y,0xb8b8ac)
  box('base',t0-.15,t1+.15,x0-.15,x1+.15,y+2.62,y+2.78,0xb6bcb8)
  // The two stairs join the gallery on opposite sides.
  for(const [t,l,r] of [[t1,x0+3.8,x1],[t0,x0,x1-3.4]]){
    box('glass',t-.02,t+.02,l,r,y+.15,y+2.62,green)
    for(const h of [.1,.95,1.75])box('base',t-.05,t+.05,l,r,y+h,y+h+.09,rail)
    const n=Math.round((r-l)/1.9)
    for(let i=0;i<=n;i++)box('base',t-.05,t+.05,l+(r-l)*i/n-.045,l+(r-l)*i/n+.045,y,y+2.62,rail)
  }
  box('glass',t0,t1,x0-.02,x0+.02,y+.15,y+2.62,green)
}

/** Grey ribbed building with the gable over exit 1, 28 by 15 m on the map. */
function gabled(b:Batch,box:Box,p:Point,ground:number,labels:Labels,at:(t:number)=>number,s:number,facing:number){
  const t0=-38,t1=-10,x0=29.5,x1=44.5,mid=(x0+x1)/2,eave=ground+8.6,ridge=ground+12.7,low=ground-.5
  box('base',t0,t1,x0,x1,low,eave,panel)
  for(const t of [t0,t1])b.quad('base',p(t,x0,eave),p(t,x1,eave),p(t,mid,ridge),p(t,mid,ridge),panel)
  for(const [a,color] of [[x0-.35,0x8e9396],[x1+.35,0x8e9396]] as const){
    const drop=.35*(ridge-eave)/(mid-x0)
    b.quad('base',p(t0-.3,a,eave-drop+.1),p(t1+.3,a,eave-drop+.1),p(t1+.3,mid,ridge+.1),p(t0-.3,mid,ridge+.1),color)
    box('base',t0-.3,t1+.3,a-.09,a+.09,eave-drop-.12,eave-drop+.12,0x73797c)
  }
  // Paler horizontal bands on the front and both long sides.
  for(let i=0;i<11;i++){
    const y=ground+.95+i*1.08,cut=y>eave?(y+.4-eave)/(ridge-eave)*(mid-x0):0
    if(cut>mid-x0-.5)break
    box('base',t0-.02,t0+.02,x0+cut,x1-cut,y,y+.4,pale)
    if(y<eave-.5)for(const x of [x0,x1])box('base',t0,t1,x-.02,x+.02,y,y+.4,pale)
  }
  const glass=(l:number,r:number,y0:number,y1:number,n:number)=>{
    box('paint',t0-.05,t0,l,r,ground+y0,ground+y1,0x2b3134)
    for(let i=0;i<=n;i++)box('base',t0-.08,t0,l+(r-l)*i/n-.03,l+(r-l)*i/n+.03,ground+y0,ground+y1,0x565d60)
    for(const y of [y0,y1])box('base',t0-.08,t0,l,r,ground+y-.03,ground+y+.03,0x565d60)
  }
  // Seen from the front, the tall window is beside the lift and the siding.
  glass(mid-2.4,mid+2.2,5.85,7.5,4)
  glass(x0+1.7,x0+2.8,.9,7.5,1)
  glass(mid-2.8,mid+2.8,.05,3.3,5)
  box('base',t0-2.3,t0,mid-3.9,mid+3.9,ground+3.3,ground+4.75,0x9da2a4)
  for(const x of [mid-3.1,mid+3.1])box('steel',t0-2.1,t0,x-.18,x+.18,ground,ground+3.3,0xb6b6ab)
  b.face(labels.exterior,at(t0-2.33),s*mid,ground+4.02,4.2,.79,facing)
  // Small paired windows above and below on the road side.
  for(let i=0;i<8;i++)for(const y of [1.2,5.4]){
    const t=t0+3+i*2.9
    box('paint',t-.42,t+.42,x1,x1+.05,ground+y,ground+y+1.05,0x2b3134)
  }
}
