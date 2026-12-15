import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,flatAt,gel,light,lining,loop,mix,monitor,pane,rail,rubber,sideAt,sides,sticker,strap,topAt,upholstery,vinyl,window,type V,type UV} from './geometry.ts'
import {placard,screen} from './printing.ts'
import {pan,back as cushionBack} from './cushion-data.ts'
import {korailBench} from './korail-seats.ts'

const steel=0xcad1d6,white=0xe6e6e2
const korail=(f:TrainSpec)=>f.code==='K1'
const moulded=(f:TrainSpec)=>korail(f)&&f.number.startsWith('312')

// Keep the unused margin at the vestibule instead of stretching the seats.
function korailSeats(m:CoachMesh,f:TrainSpec,s:number,mid:number,priority:boolean){
  const modern=moulded(f),{pitch,count:places}=korailBench(f.number)
  const count=priority?3:places
  const width=pitch*count,a=mid-width/2,b=mid+width/2
  const point=(d:number,h:number,z:number):V=>[s*(f.width/2-d),f.floor+h,z]
  const finish=modern?lining:upholstery
  const color=modern?0xe2e3df:priority?0x9e3447:0x376898
  m.box(rail,0x888c8d,point(.354,.309,mid),[.435,.09,width])
  m.box(rubber,0x54595a,point(.272,.156,mid),[.28,.274,width*.63])
  if(!m.detailed){
    m.box(finish,color,point(.386,.413,mid),[.474,.109,width])
    m.box(finish,color,point(.18,.626,mid),[.118,.397,width])
    if(modern){
      // The neighbouring coach remains visible through the open gangway.
      m.box(lining,0xd6d9d7,point(.299,1.767,mid),[.354,.022,width+.12])
      for(const q of sides){
        const z=mid+q*(width/2+.06)
        m.box(lining,white,point(.397,.398,z),[.544,.344,.04])
        m.tube(rail,steel,[point(.636,.54,z),point(.636,1.48,z),point(.473,1.767,z)],.017,4)
      }
      for(let j=0;j<count;j++){
        const pink=!priority&&j===(s===1?0:count-1)
        m.box(gel,pink?0xde5786:0xbabdbb,point(.245,.675,a+pitch*(j+.5)),[.016,.176,pitch-.066])
      }
    }
    return
  }
  for(let i=0;i<8;i++)
    m.box(rail,0x999da0,point(.418,.057+i*.027,mid),[.014,.012,width*.60])
  const shell:UV[]=[[.119,.358],[.594,.358],[.622,.367],[.64,.394],[.641,.423],[.627,.447],[.605,.459],[.564,.46],
    [.436,.438],[.33,.43],[.284,.434],[.249,.452],[.224,.485],[.198,.606],[.162,.791],[.151,.814],[.137,.821],[.119,.814]]
  for(let j=0;j<count;j++){
    const z=a+pitch*(j+.5),pregnant=!priority&&j===(s===1?0:count-1)
    if(modern){
      const profile=(u:number)=>shell.map(([d,h],i)=>{
        const lip=.018*u**4
        return point(d+(i>=12&&i<=15?lip:0),h+(i>=5&&i<=11?lip:0),z+u*pitch*.497)
      })
      const tint=pregnant?0xf7b4ca:color
      for(let n=-3;n<3;n++)m.loft(lining,tint,profile(n/3),profile((n+1)/3),true)
      // Seal both the pan and the backrest at each seam. A fan across the
      // whole concave section would close the open space above the seat.
      for(const sign of sides){
        const edge=profile(sign)
        for(let k=1;k<11;k++)m.quad(lining,tint,edge[0],edge[k],edge[k+1],edge[k+1])
        for(let k=12;k<17;k++)m.quad(lining,tint,edge[11],edge[k],edge[k+1],edge[k+1])
        m.quad(lining,tint,edge[11],edge[17],edge[0],edge[0])
      }
      // Grey back insert let into the off-white bucket, with a shallow rim.
      const pad=(d:number)=>(u:number,v:number):V=>point(d-.195*v+.018*(2*u/pitch)**4,.675+v,z+u)
      m.round(rail,0xaaaead,pad(.192),0,0,pitch-.055,.187,.029)
      m.round(gel,pregnant?0xde5786:0xbabdbb,pad(.195),0,0,pitch-.066,.176,.024)
    }else{
      for(const mesh of [pan,cushionBack])
        m.upholsteredPad(mesh,color,s,f.width/2,f.floor,z-pitch/2,z+pitch/2)
    }
    if(pregnant){
      m.sticker(sticker,placard.ad6,topAt(f.floor+.006),point(.81,0,z)[0],z,s*.36,.435)
      // Kept clear of the emergency intercom on the pillar by the door.
      m.sticker(sticker,placard.ad5,sideAt(point(.124,0,z)[0]),z,f.floor+1.182,s*.225,.245)
    }
  }
  for(const q of sides){
    const z=q<0?a:b
    // Keep the uprights outside the shoulder line of the last seated rider.
    const at=(d:number,h:number)=>point(d,h,z+q*.06)
    const plate=(dz:number)=>(d:number,h:number)=>point(d,h,z+dz)
    if(modern){
      m.housing(lining,white,plate(.029*q)(.397,.398),[.544,.344,.071],.054)
      m.round(pane,0x99b3b7,at,.397,.766,.456,.432,.032)
      m.tube(rail,steel,[at(.636,.539),at(.636,1.405),at(.628,1.508),at(.602,1.606),at(.532,1.687),at(.477,1.734),at(.475,1.766)],.016,9)
      for(const h of [.69,.966]){
        m.rod(rail,steel,at(.133,h),at(h===.69?.211:.633,h),.014)
        m.rod(rail,steel,at(.121,h),at(.14,h),.03)
      }
    }else{
      const curve:UV[]=[[.124,.166],[.338,.166],[.435,.181],[.536,.222],[.612,.302],[.65,.39],[.656,.464],[.645,.53],
        [.613,.584],[.558,.619],[.468,.633],[.308,.64],[.221,.685],[.165,.78],[.124,.805]]
      const rim=(offset:number)=>curve.map(([d,h])=>plate(q*offset)(d,h))
      for(const offset of [0,.064])m.fill(lining,white,plate(offset*q),curve)
      m.loft(lining,0xd3d3cf,rim(0),rim(.064),true)
      m.tube(lining,white,rim(.058),.011,6,true)
      m.tube(rail,steel,[at(.64,.428),at(.663,.551),at(.67,1.359),at(.652,1.503),at(.588,1.653),at(.493,1.742),at(.475,1.767)],.016,9)
      for(const h of [.825,1.055]){
        m.rod(rail,steel,at(.127,h),at(.669,h),.015)
        m.rod(rail,steel,at(.121,h),at(.14,h),.032)
      }
    }
    m.sticker(sticker,placard.ad7,flatAt(z+q*.066),at(.39,0)[0],f.floor+.39,q*.239,.074)
    m.rod(rail,steel,at(.127,1.767),at(.489,1.767),.017)
  }
  // Luggage shelf, with a rolled stainless front edge.
  m.rod(rail,steel,point(.48,1.767,a-.06),point(.48,1.767,b+.06),.02,10)
  if(modern){
    m.box(lining,0xd6d9d7,point(.299,1.767,mid),[.354,.022,width+.12])
    for(let j=0;j<3;j++)m.box(rail,0xa3abad,point(.18+j*.112,1.754,mid),[.008,.006,width+.12])
  }else{
    for(let j=0;j<6;j++)m.rod(rail,steel,point(.137+.057*j,1.767,a-.06),point(.137+.057*j,1.767,b+.06),.011,6)
    if(f.number==='5111')m.box(gel,0xd96738,point(.492,1.77,mid),[.019,.021,width+.12])
  }
  const panel=(z:number,h:number,offset=0)=>point(.141+.487*(h-1.79)+offset,h,z)
  m.loft(lining,white,[panel(a,1.79),panel(a,2.168)],[panel(b,1.79),panel(b,2.168)])
  if(!priority){
    const ad=Math.abs(mid)<.01?placard.ad1:mid*s>0?placard.ad2:placard.ad0
    const board=(u:number,v:number)=>panel(mid+s*u,1.98+v,.009)
    m.ring(rail,steel,board,0,0,.835,.342,.012,.01)
    m.sticker(sticker,ad,board,0,0,.817,.324)
    for(const sign of sides){
      const z=mid+sign*(width/2-.08)
      m.rod(rail,steel,panel(z,1.941),panel(z,1.941,.014),.016,7)
    }
  }
}

function bench(m:CoachMesh,f:TrainSpec,s:number,a:number,b:number,priority=false){
  const y=f.floor,half=f.width/2,mid=(a+b)/2
  if(korail(f))return korailSeats(m,f,s,mid,priority)
  const count=priority?3:6
  const pitch=(b-a)/count
  const x=(d:number)=>s*(half-d)
  const back=f.seat
  const frame=(z:number,h:number,d:number):V=>[x(d),y+h,z]
  // Suspended steel seat beams and the recessed equipment grille.
  m.box(rail,0x66696b,frame(mid,.315,.36),[.435,.071,b-a])
  m.box(rubber,0x4a4743,frame(mid,.158,.233),[.218,.29,(b-a)*.38])
  if(!m.detailed){
    m.box(upholstery,back,frame(mid,.409,.39),[.464,.105,b-a])
    m.box(upholstery,back,frame(mid,.634,.168),[.104,.4,b-a])
    return
  }
  for(let j=0;j<9;j++)m.box(rail,0x8c8e89,frame(mid,.045+j*.024,.345),[.012,.008,(b-a)*.35])
  // Seat sections in metres, from the underside of the front lip to
  // the top of the backrest. Cross sections narrow towards the seams.
  const shell:UV[]=[[.118,.354],[.59,.354],[.633,.374],[.648,.41],[.642,.44],[.62,.46],[.545,.46],[.37,.431],[.296,.43],[.253,.452],[.234,.491],[.208,.675],[.178,.817],[.15,.844],[.118,.835]]
  for(let j=0;j<count;j++){
    const z=a+pitch*(j+.5),pink=!priority&&j===(s===1?0:count-1)
    const color=pink?0xf183b3:back
    const shape=(u:number,outer:boolean)=>shell.map(([d,h],k):V=>{
      // Identical sample counts keep the white rim aligned to the insert.
      const pad=outer?0:.014+.011*Math.abs(u)**3
      return frame(z+pitch*u*(outer?.498:.438),h+(k>=4&&k<=10?pad:0),d+(k>=10&&k<=13?pad:0))
    })
    m.loft(lining,white,shape(-1,true),shape(1,true),true)
    // A narrow white moulding remains visible between adjacent shells.
    for(const side of sides)m.loft(lining,white,shape(side,true),shape(side,false),true)
    const steps=5
    for(let n=0;n<steps;n++)m.loft(gel,color,shape(2*n/steps-1,false),shape(2*(n+1)/steps-1,false),true)
    if(pink){
      const p=x(.809)
      m.sticker(sticker,placard.ad6,topAt(y+.006),p,z,s*.384,.461)
      m.sticker(sticker,placard.ad5,sideAt(x(.121)),z,y+1.247,s*.285,.368)
    }
  }
  const rack=.883
  const railY=y+1.91
  for(const q of sides){
    const z=q<0?a:b
    const shield:UV[]=[[.127,.325],[.556,.325],[.646,.41],[.68,.712],[.672,1.053],[.561,1.277],[.127,1.277]]
    m.fill(pane,0x94aeb5,(d,h)=>frame(z,h,d),shield)
    m.tube(rail,steel,shield.map(([d,h])=>frame(z,h,d)),.015,9,true)
    for(const h of [.504,.946,1.189])m.box(rail,steel,frame(z,h,.169),[.092,.042,.05])
    m.tube(rail,steel,[frame(z,.345,.57),frame(z,.397,.655),frame(z,.756,.699),frame(z,1.2,.69),frame(z,1.49,.618),frame(z,1.77,.49),frame(z,1.929,.472)],.017,10)
    m.tube(rail,steel,[[x(.12),y+1.777,z],[s*rack,y+1.75,z],[s*.792,y+1.785,z],[s*.726,railY,z]],.016,9)
  }
  if(!priority){
    for(const u of [1/3,2/3]){
      const z=mix(a,b,u)
      m.tube(rail,steel,[frame(z,.313,.48),frame(z,.312,.635),frame(z,.329,.684),frame(z,.386,.706),frame(z,.986,.713),frame(z,1.411,.68),frame(z,1.756,half-rack)],.016,10)
    }
  }
  const A=frame(a,1.793,.142),B=frame(a,2.168,.329)
  m.loft(lining,0xe6e7e5,[A,B],[frame(b,1.793,.142),frame(b,2.168,.329)])
  if(!priority){
    const p=(k:number,h:number):V=>frame(mid+s*(k-.5)*1.38,1.81+.338*h,.158+.17*h)
    m.card(sticker,mid*s>0?placard.ad2:placard.ad0,p(0,1),p(1,1),p(1,0),p(0,0))
  }
}

function korailHandles(m:CoachMesh,f:TrainSpec,r:number,a:number,b:number){
  const modern=moulded(f),h=f.floor+1.91
  const color=modern?0xc8cdcc:f.number==='5111'?0x6c2530:0xea612d
  const grip:UV[]=[[-.013,.006],[.013,.006],[.039,-.023],[.058,-.066],[.06,-.081],[.054,-.095],[.042,-.101],
    [-.042,-.101],[-.054,-.095],[-.06,-.081],[-.058,-.066],[-.039,-.023]]
  // Allow for the attachment collars at the ends of each overhead rail span.
  for(let bay=0;bay<10;bay++){
    const start=mix(a+.02,b-.02,bay/10),end=mix(a+.02,b-.02,(bay+1)/10)
    for(let i=0;i<5;i++){
      const z=mix(start,end,(i+.5)/5)
      const y=h-(Math.abs(z)>7.75?.256:modern&&i%2?.216:.164)
      m.tube(loop,color,grip.map(([u,v])=>[r+u,y+v,z]),.0102,6,true)
      // Flexible belt wraps around the rail, then enters the rigid ferrule.
      m.tube(strap,modern?0xb1b8b6:0xddd9c5,[[r-.004,y+.05,z],[r-.022,h-.016,z],[r-.02,h+.01,z],
        [r-.01,h+.021,z],[r+.01,h+.021,z],[r+.02,h+.01,z],[r+.022,h-.016,z],[r+.004,y+.05,z]],.006,5)
      m.rod(loop,color,[r,y+.003,z],[r,y+.069,z],.015,8)
    }
  }
}

function ceiling(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const first=korail(f),modern=moulded(f),y=f.floor,t=g.ceiling
  const a=g.cabBack+.035,b=g.back-.04,mid=(a+b)/2,l=b-a
  for(const side of sides){
    const x=side*.565
    m.box(rail,steel,[x,t-.044,mid],[.204,.086,l])
    if(f.number==='5111'&&m.detailed){
      // Paired fluorescent tubes and individual sockets on the earlier stock.
      for(let n=0;n<10;n++)for(const q of sides){
        const start=a+n*l/10,end=start+l/10
        const lamp=(z:number):V=>[x+q*.039,t-.101,z]
        m.rod(light,0xfffcf2,lamp(start+.04),lamp(end-.04),.017,7)
        m.rod(rubber,0x535659,lamp(start+.006),lamp(start+.042),.02,7)
        m.rod(rubber,0x535659,lamp(end-.042),lamp(end-.006),.02,7)
      }
    }else m.box(light,0xf6faff,[x,t-.092,mid],[.163,.024,l-.02])
    for(const q of sides)m.box(rail,0xdcdedc,[x+q*.091,t-.096,mid],[.015,.023,l])
    m.box(lining,modern?0x2d537a:first?0xadb0ac:0x368451,[side*.409,t-.023,mid],[modern?.075:.028,.052,l])
    if(!m.detailed)continue
    for(let k=0;k<10;k++){
      const z=mix(a,b,k/10)
      m.box(rail,0x999ea2,[x,t-.104,z],[.19,.01,.017])
      m.box(rail,0xb6b6b4,[side*.931,t-.016,z],[.52,.028,.014])
    }
    const r=side*.726,h=y+1.91
    m.rod(rail,steel,[r,h,a],[r,h,b],.017,10)
    for(let k=0;k<=10;k++){
      const z=mix(a+.02,b-.02,k/10)
      m.tube(rail,steel,[[r,h,z],[r+side*.048,h+.018,z],[side*.885,h+.218,z],[side*.896,t,z]],.015,9)
      m.rod(rail,steel,[r,h,z-.041],[r,h,z+.041],.027,9)
    }
    if(first){
      korailHandles(m,f,r,a,b)
      continue
    }
    for(let k=0;k<51;k++){
      const z=mix(a,b,(k+.5)/51)
      const end=Math.abs(z)>7.75
      const low=h-(end?.261:.153)-(k%2===1?.054:0)
      const grip=0xb0aba4
      const loopShape:UV[]=[[-.014,.004],[.014,.004],[.055,-.061],[.062,-.086],[.057,-.103],[.041,-.111],[-.041,-.111],[-.057,-.103],[-.062,-.086],[-.055,-.061]]
      m.tube(loop,grip,loopShape.map(([u,v])=>[r+.98*u,low+v,z+.19*u]),.0108,8,true)
      m.box(strap,grip,[r,(low+h)/2-.009,z],[.014,h-low-.021,.031])
      m.rod(rail,steel,[r,h,z-.02],[r,h,z+.02],.024,8)
      m.box(loop,grip,[r,low+.005,z],[.037,.036,.034])
    }
  }
  if(!m.detailed){
    if(modern)for(const z of [-4.6,4.6]){
      m.box(lining,white,[0,t-.212,z],[1.164,.34,.12])
      for(const q of sides)m.box(gel,0x879aae,[q*.254,t-.227,z],[.466,.27,.126])
    }
    return
  }
  for(let n=0;n<12;n++){
    const z=mix(a,b,(n+.5)/12)
    m.box(lining,0xc8c9ca,[0,t-.026,z],[.68,.052,l/12-.014])
    m.box(rubber,0x4b5057,[0,t-.058,z],[.32,.014,l/12-.125])
    for(let j=-6;j<=6;j++)m.box(rail,0xacaeac,[j*.024,t-.069,z],[.011,.02,l/12-.135])
    if(n%3===1)m.rod(lining,0xededec,[.246,t-.062,z],[.246,t-.092,z],.062,14)
  }
  const legacy=first&&!modern
  for(const z of [-4.6,4.6]){
    const y=t-(legacy?.178:.227)
    if(modern){
      // Two separate panels in one housing, with an inset central grille.
      m.housing(lining,white,[0,y,z],[1.164,.351,.12],.028)
      m.box(lining,0xc5cbca,[0,t-.046,z],[.366,.106,.09])
      for(const s of sides){
        const face=flatAt(z+s*.068)
        for(const q of sides){
          const x=q*s*.254
          m.box(rubber,0x23262b,[x,y,z+s*.059],[.469,.274,.013])
          m.sticker(monitor,q<0?screen.doorLcd:screen.doorAd,face,x,y,s*.456,.256)
          m.rod(rail,steel,[s*q*.542,y+.139,z+s*.059],[s*q*.542,y+.139,z+s*.068],.009,7)
        }
        for(let n=-2;n<=2;n++)m.box(rubber,0x616364,[n*.006,y,z+s*.061],[.003,.088-Math.abs(n)*.009,.004])
      }
      continue
    }
    m.housing(lining,white,[0,y,z],[1.091,legacy?.264:.346,.118],.021)
    m.box(rubber,0x25272b,[0,y,z],[1.015,legacy?.207:.306,.124])
    for(const s of sides){
      m.box(rail,steel,[s*.398,t-.051,z],[.031,.116,.064])
      m.sticker(monitor,screen.travel,flatAt(z+s*.064),0,y,s*.988,legacy?.181:.278)
      for(let i=-3;i<=3;i++)
        m.box(rubber,0x434547,[s*.524,y+i*.017,z],[.017,.006,.12])
    }
  }
}

function vestibule(m:CoachMesh,f:TrainSpec,g:CarSpace,z:number,side:number){
  const y=f.floor,w=g.half-.112,first=korail(f),modern=moulded(f)
  const at=(v:number)=>flatAt(z+side*v)
  const radius=modern?.556:first?.42:.608,wall=modern?0x758395:white
  for(const k of sides){
    m.sheet(lining,wall,at(0),k*radius,y,k*w,g.ceiling)
    m.box(rail,steel,[k*radius,y+1.01,z+side*.016],[.046,2.01,.048])
    const centre=k*(first?1.025:.977)
    m.ring(rail,0xbfc4c4,at(.003),centre,y+1.376,.544,.397,.019,.018)
    if(first&&m.detailed){
      const ad=k*side>0?placard.ad0:placard.ad2
      m.sticker(sticker,ad,at(.005),centre,y+1.376,side*.513,.368)
    }
    m.sticker(sticker,placard.access,at(.007),centre,y+1.65,side*.539,.114)
    m.ring(rail,0xaaaeb0,at(.009),k*.982,y+.716,.48,.362,.013,.005)
    if(!first){
      m.box(rubber,0x353a3d,[k*(radius-.027),y+1.016,z],[.052,2.032,.2])
    }
  }
  m.sheet(lining,wall,at(0),-radius,y+1.992,radius,g.ceiling)
  m.sticker(sticker,first?placard.cabNumber:placard.ad3,at(.012),0,y+2.116,side*(first?.368:.538),first?.096:.137)
  m.box(rail,steel,[0,y+.009,z],[radius*2,.018,.138])
  if(modern){
    // Clear passage into the next coach with ribbed bellows and a segmented sill.
    for(const k of sides){
      m.box(rubber,0x343a3d,[k*(radius-.029),y+1,z],[.046,2,.212])
      for(let n=0;n<5;n++)m.box(rail,0x899390,[k*(radius-.06),y+1,z+n*.039-.079],[.02,2,.012])
    }
    for(let n=0;n<4;n++)m.box(rail,0xb6bbba,[0,y+.013,z+n*.038-.057],[radius*1.82,.015,.033])
  }else if(first){
    // A sliding end door has a single high window and sheet metal kick panel.
    m.ring(rail,steel,at(-.024),0,y+1,.829,1.978,.044,.047)
    m.sheet(lining,0xc8cbca,at(-.019),-.37,y+.036,.37,y+.86)
    m.sheet(lining,0xc8cbca,at(-.019),-.37,y+1.7,.37,y+1.953)
    for(const s of sides)m.sheet(lining,0xc8cbca,at(-.019),s*.24,y+.86,s*.37,y+1.7)
    m.ring(rubber,0x30343a,at(-.017),0,y+1.28,.535,.891,.078,.037)
    m.round(window,0x436366,at(-.015),0,y+1.28,.472,.826,.05)
    const handle=(d:number,h:number)=>at(d)(.315*side,y+h)
    m.tube(rail,steel,[handle(-.02,.75),handle(.034,.75),handle(.045,.765),handle(.045,1.108),handle(.034,1.125),handle(-.02,1.125)],.013,8)
  }
  if(m.detailed){
    const x=side*(radius+(modern?.108:.133))
    m.sticker(sticker,placard.call,at(.017),x,y+1.255,side*.152,.218)
    m.box(lining,0xb2b4b3,[x,y+.495,z+side*.026],[.205,.576,.057])
    m.rod(gel,0xb62125,[x,y+.243,z+side*.111],[x,y+.651,z+side*.111],.073,14)
    m.box(rubber,0x2b3131,[x,y+.685,z+side*.115],[.115,.039,.069])
    m.box(rail,steel,[x,y+.367,z+side*.11],[.162,.044,.156])
  }
}

export function seoulSaloon(m:CoachMesh,f:TrainSpec,g:CarSpace,cab:boolean){
  const y=f.floor,w=g.half-.11,first=korail(f)
  const floor=topAt(y+.002)
  const modern=moulded(f),aisle=modern?.582:first?.473:.562
  m.sheet(vinyl,modern?0x7e8d9c:first?0x507aa7:0xc4c4bf,floor,-aisle,g.cabBack,aisle,g.back)
  for(const s of sides){
    m.sheet(vinyl,modern?0x91a0a9:first?0xb2b5ac:0x878c91,floor,s*aisle,g.cabBack,s*w,g.back)
    for(const z of f.doors){
      m.sheet(vinyl,0xe6b332,topAt(y+.005),s*(w-.03),z-f.doorWidth/2,s*w,z+f.doorWidth/2)
    }
    const edge=f.doorWidth/2+.088
    for(let i=0;i<f.doors.length-1;i++)bench(m,f,s,f.doors[i]+edge,f.doors[i+1]-edge)
    bench(m,f,s,f.doors.at(-1)!+edge,g.back-.14,true)
    if(!cab)bench(m,f,s,g.cabBack+.14,f.doors[0]-edge,true)
  }
  ceiling(m,f,g)
  vestibule(m,f,g,g.back-.031,-1)
  if(!cab)vestibule(m,f,g,g.cabBack,1)
}
