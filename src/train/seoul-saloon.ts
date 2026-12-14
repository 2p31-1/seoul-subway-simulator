import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,flatAt,gel,light,lining,loop,mix,monitor,pane,rail,rubber,sideAt,sides,sticker,strap,topAt,upholstery,vinyl,window,type V,type UV} from './geometry'
import {placard,screen} from './printing'

const steel=0xcad1d6,white=0xe6e6e2
const korail=(f:TrainSpec)=>f.code==='K1'

function bench(m:CoachMesh,f:TrainSpec,s:number,a:number,b:number,priority=false){
  const first=korail(f),y=f.floor,half=f.width/2,mid=(a+b)/2
  const count=priority?3:first?7:6
  const pitch=(b-a)/count
  const x=(d:number)=>s*(half-d)
  const back=priority&&first?0x922637:f.seat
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
  const face:UV[]=[[.137,.358],[.57,.358],[.612,.375],[.634,.398],[.635,.428],[.62,.452],[.573,.46],[.466,.447],[.343,.433],[.28,.433],[.241,.453],[.228,.482],[.225,.556],[.207,.67],[.18,.782],[.164,.811],[.133,.817],[.117,.804],[.117,.374]]
  for(let j=0;j<count;j++){
    const z=a+pitch*(j+.5),pink=!first&&!priority&&j===(s===1?0:count-1)
    const color=pink?0xf183b3:back
    const shape=(u:number,outer:boolean)=>(first?face:shell).map(([d,h],k):V=>{
      const edge=Math.abs(u)
      if(!first){
        // Identical sample counts keep the white rim aligned to the insert.
        // The seat and back pads project from the plastic, including the
        // shallowest point at the centre of the moulded seat.
        const pad=outer?0:.014+.011*edge**3
        return frame(z+pitch*u*(outer?.498:.438),h+(k>=4&&k<=10?pad:0),d+(k>=10&&k<=13?pad:0))
      }
      const t=.015-.034*edge**6
      return frame(z+pitch*u*.496,h+(k>=4&&k<=10?t:0),d+(k>=11&&k<=15?t:0)+.009)
    })
    if(!first){
      m.loft(lining,white,shape(-1,true),shape(1,true),true)
      // A narrow white moulding remains visible between adjacent shells.
      for(const side of sides)m.loft(lining,white,shape(side,true),shape(side,false),true)
    }
    const finish=first?upholstery:gel
    const steps=first?8:5
    for(let n=0;n<steps;n++)m.loft(finish,color,shape(2*n/steps-1,false),shape(2*(n+1)/steps-1,false),true)
    if(pink||first&&!priority&&j===(s===1?0:count-1)){
      const p=x(.809)
      m.sticker(sticker,placard.ad6,topAt(y+.006),p,z,s*.384,.461)
      m.sticker(sticker,placard.ad5,sideAt(x(.121)),z,y+1.247,s*.285,.368)
    }
  }
  const rack=first?.938:.883
  const railY=y+1.91
  for(const q of sides){
    const z=q<0?a:b
    if(first){
      const curve:UV[]=[[.119,.154],[.34,.154],[.44,.178],[.546,.237],[.62,.316],[.661,.407],[.671,.51],[.653,.599],[.6,.677],[.516,.742],[.408,.791],[.266,.82],[.119,.827]]
      const outline=(dz:number)=>curve.map(([d,h])=>frame(z+dz,h,d))
      for(const k of sides)m.fill(lining,white,(d,h)=>frame(z+k*.017,h,d),curve)
      m.loft(lining,0xd3d3cf,outline(-.017),outline(.017),true)
      m.tube(lining,0xf6f6f2,outline(0),.018,7,true)
      m.sticker(sticker,placard.ad7,flatAt(z+q*.018),x(.374),y+.451,q*.304,.091)
      m.tube(rail,steel,[[x(.648),y+.385,z],[x(.673),y+.53,z],[x(.681),y+.842,z],[x(.662),y+1.17,z],[x(.627),y+1.44,z],[s*rack,y+1.756,z]],.016,10)
    }else{
      const shield:UV[]=[[.127,.325],[.556,.325],[.646,.41],[.68,.712],[.672,1.053],[.561,1.277],[.127,1.277]]
      m.fill(pane,0x94aeb5,(d,h)=>frame(z,h,d),shield)
      m.tube(rail,steel,shield.map(([d,h])=>frame(z,h,d)),.015,9,true)
      for(const h of [.504,.946,1.189])m.box(rail,steel,frame(z,h,.169),[.092,.042,.05])
      m.tube(rail,steel,[frame(z,.345,.57),frame(z,.397,.655),frame(z,.756,.699),frame(z,1.2,.69),frame(z,1.49,.618),frame(z,1.77,.49),frame(z,1.929,.472)],.017,10)
    }
    m.tube(rail,steel,[[x(.12),y+1.777,z],[s*rack,y+1.75,z],[s*.792,y+1.785,z],[s*.726,railY,z]],.016,9)
  }
  if(!priority){
    for(const u of (first?[.5]:[1/3,2/3])){
      const z=mix(a,b,u)
      m.tube(rail,steel,[frame(z,.313,.48),frame(z,.312,.635),frame(z,.329,.684),frame(z,.386,.706),frame(z,.986,.713),frame(z,1.411,.68),frame(z,1.756,half-rack)],.016,10)
    }
  }
  if(first){
    m.box(lining,0xc6ced0,[s*1.183,y+1.769,mid],[.478,.039,b-a])
    m.rod(rail,steel,[s*rack,y+1.77,a],[s*rack,y+1.77,b],.022,10)
    for(let j=0;j<Math.floor((b-a)/.152);j++)
      m.box(rubber,0x717b83,[s*1.209,y+1.748,a+(j+.5)*.152],[.313,.003,.012])
  }
  const A=frame(a,1.793,.142),B=frame(a,2.168,.329)
  m.loft(lining,0xe6e7e5,[A,B],[frame(b,1.793,.142),frame(b,2.168,.329)])
  if(!priority){
    const p=(k:number,h:number):V=>frame(mid+s*(k-.5)*1.38,1.81+.338*h,.158+.17*h)
    m.card(sticker,mid*s>0?placard.ad2:placard.ad0,p(0,1),p(1,1),p(1,0),p(0,0))
  }
}

function ceiling(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const first=korail(f),y=f.floor,t=g.ceiling
  const a=g.cabBack+.035,b=g.back-.04,mid=(a+b)/2,l=b-a
  for(const side of sides){
    const x=side*.565
    m.box(rail,steel,[x,t-.044,mid],[.204,.086,l])
    m.box(light,0xf6faff,[x,t-.092,mid],[.163,.024,l-.02])
    for(const q of sides)m.box(rail,0xdcdedc,[x+q*.091,t-.096,mid],[.015,.023,l])
    m.box(lining,first?0x565c62:0x368451,[side*.423,t-.023,mid],[.028,.052,l])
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
    for(let k=0;k<51;k++){
      const z=mix(a,b,(k+.5)/51)
      const end=Math.abs(z)>7.75
      const low=h-(end?.261:.153)-(k%2===1?.054:0)
      const grip=first?0xef6224:0xb0aba4
      const loopShape:UV[]=[[-.014,.004],[.014,.004],[.055,-.061],[.062,-.086],[.057,-.103],[.041,-.111],[-.041,-.111],[-.057,-.103],[-.062,-.086],[-.055,-.061]]
      m.tube(loop,grip,loopShape.map(([u,v])=>[r+.98*u,low+v,z+.19*u]),.0108,8,true)
      m.box(strap,first?0xb43824:grip,[r,(low+h)/2-.009,z],[.014,h-low-.021,.031])
      m.rod(rail,steel,[r,h,z-.02],[r,h,z+.02],.024,8)
      m.box(loop,grip,[r,low+.005,z],[.037,.036,.034])
    }
  }
  if(!m.detailed)return
  for(let n=0;n<12;n++){
    const z=mix(a,b,(n+.5)/12)
    m.box(lining,0xc8c9ca,[0,t-.026,z],[.68,.052,l/12-.014])
    m.box(rubber,0x4b5057,[0,t-.058,z],[.32,.014,l/12-.125])
    for(let j=-6;j<=6;j++)m.box(rail,0xacaeac,[j*.024,t-.069,z],[.011,.02,l/12-.135])
    if(n%3===1)m.rod(lining,0xededec,[.246,t-.062,z],[.246,t-.092,z],.062,14)
  }
  const legacy=['311047','5111'].includes(f.number)
  for(const z of [-4.6,4.6]){
    const y=t-(legacy?.178:.227)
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
  const y=f.floor,w=g.half-.112,first=korail(f)
  const at=(v:number)=>flatAt(z+side*v)
  const radius=first?.42:.608
  for(const k of sides){
    m.sheet(lining,white,at(0),k*radius,y,k*w,g.ceiling)
    m.box(rail,steel,[k*radius,y+1.01,z+side*.016],[.046,2.01,.048])
    m.ring(rail,0xbfc4c4,at(.003),k*.977,y+1.376,.544,.397,.019,.018)
    m.sticker(sticker,placard.access,at(.007),k*.977,y+1.65,side*.539,.114)
    m.ring(rail,0xaaaeb0,at(.009),k*.982,y+.716,.48,.362,.013,.005)
    if(!first){
      m.box(rubber,0x353a3d,[k*(radius-.027),y+1.016,z],[.052,2.032,.2])
    }
  }
  m.sheet(lining,white,at(0),-radius,y+1.992,radius,g.ceiling)
  m.sticker(sticker,first?placard.cabNumber:placard.ad3,at(.012),0,y+2.116,side*.538,.137)
  m.box(rail,steel,[0,y+.009,z],[radius*2,.018,.138])
  if(first){
    m.ring(rail,steel,at(-.024),0,y+1,.829,1.978,.044,.06)
    m.round(window,0x436366,at(-.021),0,y+1,.735,1.866,.039)
    m.box(rail,steel,[.33*side,y+.95,z+side*.036],[.034,.366,.045])
  }
  if(m.detailed){
    const x=side*(radius+.133)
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
  const aisle=first?.473:.562
  m.sheet(vinyl,first?0x628bb4:0xc4c4bf,floor,-aisle,g.cabBack,aisle,g.back)
  for(const s of sides){
    m.sheet(vinyl,first?0xb2b5ac:0x878c91,floor,s*aisle,g.cabBack,s*w,g.back)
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
