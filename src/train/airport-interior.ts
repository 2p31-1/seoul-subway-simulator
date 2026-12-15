import type {TrainSpec} from './fleet.ts'
import type {CarSpace} from './shell.ts'
import {
  type CoachMesh,type Rect,type Surface,type V,type UV,flatAt,gel,light,lining,loop,mix,monitor,pane,
  rail,rubber,sides,sticker,strap,topAt,upholstery,vinyl
} from './geometry.ts'
import {pan,back} from './cushion-data.ts'
import {airportPlacard,placard,screen} from './printing.ts'

// Series 2000 fourth batch. The seat width is published. Heights, bay
// margins, materials and luggage racks are estimates from photographs.
// https://www.kric.go.kr/jsp/board/portal/sub01/railNewsDetail.jsp?p_id1=M01060101&p_id2=640482&p_id3=2025.06.23
// https://v.daum.net/v/20250913075616281
// https://www.fnnews.com/news/202509120831124939
// https://wmiraew.tistory.com/374
export const airportBench={count:6,pitch:.48}
const white=0xeff0f1,steel=0xc9ccca,blue=0x285da6,skirt=0x6784a4,cloth=0x7793ab
const [u,v,w,h]=screen.travel
// The door display, two door telltales and gangway LED share one live texture.
const route:Rect=[u,v,w,h*.826]
const gangway:Rect=[u+w*.054,v+h*.847,w*.892,h*.15]
const lamp=(s:number):Rect=>[u+w*(s<0?.009:.967),v+h*.9,w*.024,h*.06]

function divider(m:CoachMesh,f:TrainSpec,s:number,z:number){
  const at:Surface=(d,y)=>[s*(f.width/2-d),f.floor+y,z]
  const outline:UV[]=[[.132,.172],[.644,.172],[.644,.485],[.132,.641]]
  const profile=outline.map(([x,y])=>at(x,y))
  m.loft(lining,skirt,profile,profile.map(([x,y,z])=>[x,y,z+.023]),true)
  for(const a of [0,.023])m.fill(lining,skirt,(d,h)=>[s*(f.width/2-d),f.floor+h,z+a],outline)
  m.quad(pane,0xbed8db,at(.139,.598),at(.632,.465),at(.632,1.508),at(.139,1.841))
  m.rod(rail,steel,at(.111,1.849),at(.637,1.503),.023,7)
  m.tube(rail,steel,[at(.635,.178),at(.635,1.548),at(.656,1.615),at(.846,1.811),at(.864,1.868),at(.864,2.265)],.017,8)
  // Frosted stripes break around a plane silhouette on the clear partition.
  const frost:Surface=(x,y)=>[s*(f.width/2-.389-x),f.floor+.905+y,z+.002]
  for(let k=-11;k<=11;k++){
    const x=k*.019
    const low=-.316-.28*x
    const high=.32-Math.abs(x)*.34
    if(Math.abs(x)>.128)m.sheet(lining,white,frost,x-.002,low,x+.002,high)
    else{
      m.sheet(lining,white,frost,x-.002,low,x+.002,-.14)
      m.sheet(lining,white,frost,x-.002,.113,x+.002,high)
    }
  }
  for(const q of sides){
    m.quad(lining,white,frost(0,0),frost(.122*q,-.076),frost(.122*q,-.043),frost(0,.042))
    m.quad(lining,white,frost(0,-.089),frost(.054*q,-.118),frost(.054*q,-.095),frost(0,-.065))
  }
  m.round(lining,white,frost,0,-.012,.035,.195,.016,2)
}

function seats(m:CoachMesh,f:TrainSpec,s:number,mid:number,priority=false){
  const count=priority?3:airportBench.count,{pitch}=airportBench
  const a=mid-count*pitch/2,b=mid+count*pitch/2
  const at=(d:number,y:number,z=mid):V=>[s*(f.width/2-d),f.floor+y,z]
  m.box(lining,skirt,at(.134,.322),[.042,.574,b-a])
  m.box(rail,steel,at(.356,.333),[.442,.071,b-a])
  if(!m.detailed){
    m.box(upholstery,cloth,at(.382,.411),[.461,.087,b-a])
    m.box(upholstery,cloth,at(.19,.612),[.121,.367,b-a])
    return
  }
  for(let k=0;k<count;k++){
    const start=a+pitch*k
    const reserved=!priority&&Math.abs(mid)>2&&s*mid>0&&k===(s<0?0:count-1)
    const color=reserved?0xb41c54:cloth
    for(const pad of [pan,back])m.upholsteredPad(pad,color,s,f.width/2,f.floor,start,start+pitch)
    if(reserved){
      m.sheet(vinyl,0xc52e5d,topAt(f.floor+.006),s*.28,start,s*.91,start+pitch)
      m.sticker(sticker,placard.maternityFloor,(u,v)=>[s*(.591-v),f.floor+.008,start+pitch/2-s*u],0,0,.45,.45)
    }
  }
  for(const z of [a-.027,b+.005])divider(m,f,s,z)
  if(priority)m.sticker(sticker,airportPlacard.priorityFloor,topAt(f.floor+.008),s*.599,mid,.343,-.998)
  if(!priority)m.tube(rail,steel,[at(.41,.318),at(.584,.312),at(.628,.327),at(.655,.363),at(.657,1.494),
    at(.674,1.556),at(.844,1.779),at(.86,1.846),at(.86,2.265)],.016,8)
}

function ceiling(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const a=g.cabBack+.04,b=g.back-.05,mid=(a+b)/2,len=b-a,t=g.ceiling
  for(const s of sides){
    m.box(lining,white,[s*.934,t-.059,mid],[.246,.101,len])
    m.box(light,0xfffcf4,[s*.945,t-.116,mid],[.19,.021,len-.02])
    m.box(rail,steel,[s*.824,t-.115,mid],[.014,.026,len])
    m.box(rubber,0x585c61,[s*.335,t-.017,mid],[.022,.018,len])
    if(!m.detailed)continue
    // The wide network map sits on the canted panel above the centre seats.
    const panel=(depth:number):Surface=>(u,v)=>[s*(g.half-.247-depth-v*.59),t-.286+v,u]
    m.ring(lining,white,panel(0),0,0,1.31,.388,.052,.025)
    m.sticker(sticker,placard.airportMap,panel(.004),0,0,s*1.237,.361)
    const x=s*.696,y=f.floor+1.917
    m.rod(rail,steel,[x,y,a],[x,y,b],.017,10)
    for(let k=0;k<=11;k++){
      const z=mix(a+.036,b-.036,k/11)
      m.rod(rail,steel,[x,y,z],[x,t,z],.014,7)
      m.rod(rail,steel,[x,y,z-.033],[x,y,z+.033],.023,8)
    }
    for(let k=0;k<50;k++){
      const z=mix(a,b,(k+.5)/50)
      if(f.doors.some(d=>Math.abs(z-d)<.47))continue
      const base=y-(k%2===0?.127:.18)
      m.rod(rail,steel,[x,y,z-.026],[x,y,z+.026],.027,8)
      m.rod(strap,0x92979a,[x,y,z],[x,base,z],.012,5)
      const triangular=Math.abs(z)<7.7
      const shape=triangular?[[0,0],[.021,-.01],[.067,-.086],[.066,-.109],[.052,-.122],
        [-.052,-.122],[-.066,-.109],[-.067,-.086],[-.021,-.01]]:
        Array.from({length:12},(_,j)=>[.065*Math.sin(j*Math.PI/6),.065*(Math.cos(j*Math.PI/6)-1)])
      m.tube(loop,blue,shape.map(([dx,dy])=>[x+dx*.94,base+dy,z+dx*.34]),.012,7,true)
    }
  }
  if(!m.detailed)return
  for(let j=0;j<12;j++){
    const z=mix(a,b,(j+.5)/12)
    m.box(lining,0xdddfe0,[0,t-.017,z],[.585,.033,len/12-.01])
    m.box(rubber,0x373f48,[0,t-.037,z],[.236,.015,len/12-.24])
    for(let k=-5;k<=5;k++)m.box(lining,white,[k*.022,t-.051,z],[.012,.02,len/12-.246])
    if(j%3===0){
      m.rod(lining,white,[0,t-.053,z],[0,t-.086,z],.079,10)
      m.rod(rubber,0x272a2e,[0,t-.083,z],[0,t-.104,z],.044,10)
    }
  }
}

function door(m:CoachMesh,f:TrainSpec,s:number,z:number){
  const y=f.floor+2.041,x=s*(f.width/2-.252)
  // Sloped enclosure over the door pocket, with corner indicators below.
  const face=(off:number):Surface=>(u,v)=>[x-s*(.48*v+off),y+v,z+u]
  const profile=(dz:number):V[]=>[face(0)(dz,-.16),face(0)(dz,.16),face(-.166)(dz,.16),face(-.056)(dz,-.16)]
  const left=profile(-.696),right=profile(.696)
  m.loft(lining,0xc6cbd4,left,right,true)
  for(const p of [left,right])m.quad(lining,white,p[0],p[1],p[2],p[3])
  m.sheet(rubber,0x222837,face(.002),-.512,-.127,.512,.127)
  if(!m.detailed)return
  m.sticker(monitor,route,face(.004),0,0,s*1.009,.244)
  for(const sign of sides){
    const at:Surface=(u,v)=>[s*(f.width/2-.159),y-.176+v,z+sign*(f.doorWidth*.5+.016+u)]
    m.box(lining,white,[s*(f.width/2-.136),y-.231,z+sign*(f.doorWidth*.5+.07)],[.041,.146,.126])
    m.box(rail,steel,[s*(f.width/2-.138),y-.101,z+sign*(f.doorWidth*.5+.07)],[.039,.127,.126])
    const a=at(0,0),b=at(.109,0),c=at(0,-.109)
    m.card(monitor,lamp(s),a,b,c,c)
  }
}

function passage(m:CoachMesh,f:TrainSpec,g:CarSpace,z:number,side:number){
  const y=f.floor,w=g.half-.111
  for(const s of sides){
    m.sheet(lining,white,flatAt(z),s*.618,y,s*w,g.ceiling)
    m.box(rubber,0x35404e,[s*.588,y+1.01,z],[.061,2.02,.206])
    m.box(lining,skirt,[s*.731,y+1.014,z+side*.03],[.225,2.027,.057])
    if(!m.detailed)continue
    const x=s*.734
    m.tube(rail,steel,[[x,y+.234,z],[x,y+.289,z+side*.098],[x,y+1.731,z+side*.098],[x,y+1.787,z]],.018,8)
    const wall=flatAt(z+side*.009)
    if(side!==s){
      m.ring(rail,steel,wall,s*1.144,y+1.503,.43,.715,.009,.005)
      m.sticker(sticker,airportPlacard.panto,wall,s*.991,y+1.067,side*.114,.04)
      continue
    }
    // Set 223: the map, CCTV notice, intercom and car number share the
    // right cabinet. They don't repeat on the opposite inspection hatch.
    m.ring(rail,steel,wall,s*1.13,y+1.041,.523,1.659,.009,.004)
    m.sticker(sticker,airportPlacard.maker,wall,s*.996,y+2.072,side*.171,.092)
    m.sticker(monitor,side>0?screen.carLabel:screen.hotline,wall,s*1.047,y+1.952,side*.284,.074)
    m.sticker(sticker,airportPlacard.cctv,wall,s*1.021,y+1.78,side*.166,.104)
    m.sticker(sticker,airportPlacard.controller,wall,s*1.294,y+1.801,side*.14,.068)
    m.sticker(sticker,placard.airportChart,wall,s*1.143,y+1.577,side*.428,.223)
    m.sticker(sticker,airportPlacard.intercom,wall,s*1.117,y+1.209,side*.204,.162)
    m.sticker(sticker,airportPlacard.extinguisher,wall,s*1.001,y+.943,side*.188,.138)
    m.box(rail,steel,[s*.944,y+1.22,z+side*.009],[.114,.19,.016])
    m.rod(rail,0x2c343b,[s*.944,y+1.23,z+side*.018],[s*.944,y+1.23,z+side*.026],.012,9)
    for(const h of [1.169,1.281])for(const k of [-1,0,1])
      m.rod(rubber,0x24272b,[s*(.944+k*.012),y+h,z+side*.018],[s*(.944+k*.012),y+h,z+side*.02],.003,5)
  }
  m.sheet(lining,white,flatAt(z),-.618,y+2.008,.618,g.ceiling)
  m.box(rail,steel,[0,y+.012,z],[1.186,.024,.203])
  m.box(rubber,0x171c22,[0,y+2.131,z],[.889,.095,.044])
  if(m.detailed)m.sticker(monitor,gangway,flatAt(z+side*.024),0,y+2.131,side*.877,.079)
}

function cabPartition(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const y=f.floor,z=g.cabBack,w=g.half-.111
  const wall=flatAt(z)
  for(const s of sides)m.sheet(lining,white,wall,s*.133,y,s*w,g.ceiling)
  m.sheet(lining,white,wall,-.133,y,.133,y+1.015)
  m.sheet(lining,white,wall,-.133,y+1.73,.133,g.ceiling)
  m.ring(rail,steel,flatAt(z+.003),0,y+1.013,.631,2.023,.035,.018)
  m.ring(rubber,0x252a30,flatAt(z+.006),0,y+1.371,.318,.768,.096,.028)
  m.round(pane,0x405464,flatAt(z+.004),0,y+1.371,.276,.722,.075,3)
  m.box(rail,steel,[-.239,y+.929,z+.015],[.029,.152,.026])
  if(!m.detailed)return
  m.sticker(monitor,gangway,flatAt(z+.007),-.864,y+2.115,.88,.083)
  m.sticker(monitor,screen.carLabel,flatAt(z+.008),0,y+1.867,.312,.098)
  m.sticker(sticker,placard.call,flatAt(z+.009),.912,y+1.382,.127,.182)
  m.sticker(sticker,placard.staff,flatAt(z+.007),0,y+.839,.181,.072)
  m.ring(rail,steel,flatAt(z+.004),-.866,y+1.487,.916,.778,.018,.006)
  m.box(rail,steel,[.979,y+.535,z+.057],[.235,.627,.112])
  m.rod(gel,0xc1212c,[.979,y+.227,z+.143],[.979,y+.642,z+.143],.072,12)
  m.box(rubber,0x24262b,[.979,y+.675,z+.143],[.111,.042,.058])
  for(const h of [.736,.89])m.rod(rail,steel,[-1.259,y+h,z+.058],[-.419,y+h,z+.058],.014,8)
}

function baggage(m:CoachMesh,f:TrainSpec,s:number,mid:number){
  const point=(d:number,h:number,z:number):V=>[s*(f.width/2-d),f.floor+h,mid+z]
  for(const dz of [-.55,.55]){
    m.box(lining,skirt,point(.393,.72,dz),[.544,1.43,.038])
    m.tube(rail,steel,[point(.164,1.423,dz),point(.182,1.51,dz),point(.609,1.51,dz),point(.651,1.423,dz)],.018,6)
  }
  for(const y of [.1,.81,1.4]){
    m.box(rail,steel,point(.394,y,0),[.537,.038,1.09])
    m.rod(rail,steel,point(.653,y+.04,-.536),point(.653,y+.04,.536),.018,7)
  }
}

export function airportInterior(m:CoachMesh,f:TrainSpec,g:CarSpace,cab:boolean){
  const floor=topAt(f.floor+.002),w=g.half-.11
  m.sheet(vinyl,0xa9b6c1,floor,-.643,g.cabBack,.643,g.back)
  for(const s of sides){
    m.sheet(vinyl,0x485b71,floor,s*.643,g.cabBack,s*w,g.back)
    for(const z of f.doors)door(m,f,s,z)
    for(let i=1;i<f.doors.length;i++)seats(m,f,s,(f.doors[i-1]+f.doors[i])/2)
    if(!cab){
      baggage(m,f,s,s*8.728)
      seats(m,f,s,-s*8.735,true)
    }else if(s>0)seats(m,f,s,8.735,true)
    else for(const h of [.7,.89])m.rod(rail,steel,[s*1.372,f.floor+h,8.045],[s*1.372,f.floor+h,9.435],.017)
  }
  ceiling(m,f,g)
  passage(m,f,g,g.back-.029,-1)
  if(cab)cabPartition(m,f,g)
  else passage(m,f,g,g.cabBack,1)
}
