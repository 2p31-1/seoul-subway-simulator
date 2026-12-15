import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,flatAt,gel,light,lining,loop,mix,monitor,pane,rail,rubber,sides,sticker,strap,topAt,upholstery,vinyl,window,type V,type UV} from './geometry.ts'
import {placard,screen} from './printing.ts'
import {pan,back as cushionBack} from './cushion-data.ts'
import {seatKind,seatColour,mouldedSeat,saloonProfile,doorMonitor} from './saloon-profile.ts'
import {maternityMark,shapedBench} from './saloon-seats.ts'
import {gtxEndBay,gtxEndLed,gtxSeats} from './gtx-interior.ts'

const steel=0xcad1d6,white=0xe6e6e2
const korail=(f:TrainSpec)=>/^K[1cdfh]$/.test(f.code)
const moulded=(f:TrainSpec)=>saloonProfile(f)?.trim==='bucket'

// Keep the unused margin at the vestibule instead of stretching the seats.
function korailSeats(m:CoachMesh,f:TrainSpec,s:number,mid:number,priority:boolean){
  const plan=saloonProfile(f)!
  const modern=moulded(f),{pitch,count:places}=plan
  const count=priority?3:places
  const width=pitch*count,a=mid-width/2,b=mid+width/2
  const point=(d:number,h:number,z:number):V=>[s*(f.width/2-d),f.floor+h,z]
  const finish=modern?lining:upholstery
  const color=modern?0xe2e3df:priority?plan.priority:plan.seat
  const category=(i:number)=>seatKind(f,s,mid,i,priority)
  const tintAt=(i:number)=>seatColour(plan,category(i))
  m.box(rail,0x888c8d,point(.354,.309,mid),[.435,.09,width])
  m.box(rubber,0x54595a,point(.272,.156,mid),[.28,.274,width*.63])
  if(!m.detailed){
    for(let j=0;j<count;j++){
      const z=a+pitch*(j+.5)
      const shell=modern?(category(j)==='maternity'?0xf7b4ca:color):tintAt(j)
      m.box(finish,shell,point(.386,.413,z),[.474,.109,pitch])
      m.box(finish,shell,point(.18,.626,z),[.118,.397,pitch])
    }
    if(modern){
      // The neighbouring coach remains visible through the open gangway.
      m.box(lining,0xd6d9d7,point(.299,1.767,mid),[.354,.022,width+.12])
      for(const q of sides){
        const z=mid+q*(width/2+.06)
        m.box(lining,white,point(.397,.398,z),[.544,.344,.04])
        m.tube(rail,steel,[point(.636,.54,z),point(.636,1.48,z),point(.473,1.767,z)],.017,4)
      }
      for(let j=0;j<count;j++){
        m.box(gel,tintAt(j),point(.245,.675,a+pitch*(j+.5)),[.016,.176,pitch-.066])
      }
    }
    return
  }
  for(let i=0;i<8;i++)
    m.box(rail,0x999da0,point(.418,.057+i*.027,mid),[.014,.012,width*.60])
  const shell:UV[]=[[.119,.358],[.594,.358],[.622,.367],[.64,.394],[.641,.423],[.627,.447],[.605,.459],[.564,.46],
    [.436,.438],[.33,.43],[.284,.434],[.249,.452],[.224,.485],[.198,.606],[.162,.791],[.151,.814],[.137,.821],[.119,.814]]
  for(let j=0;j<count;j++){
    const z=a+pitch*(j+.5),pregnant=category(j)==='maternity'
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
      m.round(gel,tintAt(j),pad(.195),0,0,pitch-.066,.176,.024)
    }else{
      for(const mesh of [pan,cushionBack])
        m.upholsteredPad(mesh,tintAt(j),s,f.width/2,f.floor,z-pitch/2,z+pitch/2)
    }
    if(pregnant)maternityMark(m,f,s,z)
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
    m.sticker(sticker,placard.korail,flatAt(z+q*.066),at(.39,0)[0],f.floor+.39,q*.239,.074)
    m.rod(rail,steel,at(.127,1.767),at(.489,1.767),.017)
  }
  // Luggage shelf, with a rolled stainless front edge.
  m.rod(rail,steel,point(.48,1.767,a-.06),point(.48,1.767,b+.06),.02,10)
  if(modern){
    m.box(lining,0xd6d9d7,point(.299,1.767,mid),[.354,.022,width+.12])
    for(let j=0;j<3;j++)m.box(rail,0xa3abad,point(.18+j*.112,1.754,mid),[.008,.006,width+.12])
    if(!priority){
      // Formed pan dividers bend out into the aisle, past seated shoulders.
      for(const k of count===6?[3]:[2,5]){
        const at=(d:number,h:number)=>point(d,h,a+k*pitch)
        m.tube(rail,steel,[at(.46,.318),at(.642,.318),at(.702,.336),at(.752,.389),
          at(.775,.471),at(.775,1.137),at(.794,1.768),at(.834,1.91)],.016,9)
        m.rod(rail,steel,at(.775,1.765),at(.471,1.765),.015,8)
      }
    }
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
  const plan=saloonProfile(f)!
  if(plan.trim==='gtx')return gtxSeats(m,f,s,mid,priority)
  if(plan.trim==='bucket'||plan.trim==='legacy')return korailSeats(m,f,s,mid,priority)
  if(plan.trim!=='moulded')return shapedBench(m,f,s,mid,priority)
  const count=priority?3:plan.count
  const seats=Array.from({length:count},(_,i)=>mouldedSeat(f,s,mid,i,priority))
  a=seats[0].z-seats[0].pitch/2
  b=seats[count-1].z+seats[count-1].pitch/2
  const x=(d:number)=>s*(half-d)
  const back=priority?plan.priority:plan.seat
  const frame=(z:number,h:number,d:number):V=>[x(d),y+h,z]
  // Suspended steel seat beams and the recessed equipment grille.
  m.box(rail,0x66696b,frame(mid,.315,.36),[.435,.071,b-a])
  m.box(rubber,0x484b4d,frame(mid,.268,.326),[.383,.127,(b-a)-.13])
  if(!m.detailed){
    for(const {z,pitch,pink} of seats){
      const tint=pink?seatColour(plan,'maternity'):back
      m.box(gel,tint,frame(z,.409,.39),[.464,.105,pitch])
      m.box(gel,tint,frame(z,.634,.168),[.104,.4,pitch])
    }
    return
  }
  // Shallow ventilated enclosures under the moulded seats are suspended,
  // leaving a strip of clear floor all the way under the bench.
  for(let j=0;j<5;j++)m.box(rail,steel,frame(mid,.209+j*.028,.524),[.016,.014,b-a-.11])
  for(let j=0;j<=count;j++)m.box(rail,steel,frame(mix(a+.059,b-.059,j/count),.266,.531),[.019,.12,.029])
  // Seat sections in metres, from the underside of the front lip to
  // the top of the backrest. Cross sections narrow towards the seams.
  const shell:UV[]=[[.118,.354],[.59,.354],[.633,.374],[.648,.41],[.642,.44],[.62,.46],[.545,.46],[.37,.431],[.296,.43],[.253,.452],[.234,.491],[.208,.675],[.178,.817],[.15,.844],[.118,.835]]
  for(const {z,pitch,pink} of seats){
    const color=pink?seatColour(plan,'maternity'):back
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
      if(f.code==='K3')m.box(lining,0xc5c6c7,frame(z,1.109,.119),[.008,.385,.37])
      maternityMark(m,f,s,z)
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
    m.tube(rail,steel,[frame(z,.345,.57),frame(z,.397,.655),frame(z,.756,.699),frame(z,1.2,.69),frame(z,1.49,.618),frame(z,1.762,.49)],.017,10)
    m.tube(rail,steel,[[x(.12),y+1.777,z],[s*rack,y+1.75,z],[s*.792,y+1.785,z],[s*.726,railY,z]],.016,9)
  }
  if(!priority){
    // 316: the stanchion is offset from the middle, alongside seat four.
    // https://img.khan.co.kr/news/2022/02/14/l_2022021401001566500139982.jpg
    const splits=f.code==='K2'?[2,4]:f.code==='K3'?[s>0?4:2]:[3]
    for(const position of splits){
      const z=seats[position].z-seats[position].pitch/2
      m.tube(rail,steel,[frame(z,.313,.48),frame(z,.312,.635),frame(z,.329,.684),frame(z,.386,.706),frame(z,.986,.713),frame(z,1.411,.68),frame(z,1.756,half-rack),frame(z,1.91,half-.726)],.016,10)
    }
  }
  const A=frame(a,1.793,.142),B=frame(a,2.168,.329)
  m.loft(lining,0xe6e7e5,[A,B],[frame(b,1.793,.142),frame(b,2.168,.329)])
  if(!priority){
    const p=(k:number,h:number):V=>frame(mid+s*k,1.98+h,.244+.499*h)
    const n=(mid*s<-.1?0:mid*s>.1?2:1)+(s>0&&f.code!=='K2'?3:0)
    m.ring(rail,steel,p,0,0,.678,.314,.008,.009)
    m.sticker(sticker,placard['ad'+n],p,0,0,.66,.296)
    if(f.code==='K3')for(const q of sides){
      const holder=(u:number,v:number)=>frame(mid+q*1.183+u,1.522+v,.122)
      m.ring(rail,steel,holder,0,0,.433,.313,.006,.013)
      m.round(pane,0xcad6e0,holder,0,0,.407,.287,.004)
    }
  }
}

function korailHandles(m:CoachMesh,f:TrainSpec,r:number,a:number,b:number){
  const modern=moulded(f),h=f.floor+1.91
  const color=saloonProfile(f)!.strap
  const grip:UV[]=[[-.013,.006],[.013,.006],[.039,-.023],[.058,-.066],[.06,-.081],[.054,-.095],[.042,-.101],
    [-.042,-.101],[-.054,-.095],[-.06,-.081],[-.058,-.066],[-.039,-.023]]
  // Allow for the attachment collars at the ends of each overhead rail span.
  for(let bay=0;bay<10;bay++){
    const start=mix(a+.02,b-.02,bay/10),end=mix(a+.02,b-.02,(bay+1)/10)
    for(let i=0;i<5;i++){
      const z=mix(start,end,(i+.5)/5)
      if(f.doors.some(d=>Math.abs(d-z)<.26))continue
      const y=h-(Math.abs(z)>7.75?.256:(modern||f.code==='Kh')&&i%2?.216:.164)
      m.tube(loop,color,grip.map(([u,v])=>[r+u,y+v,z]),.0102,6,true)
      if(f.code==='Kc'){
        m.box(strap,color,[r,(h+y)/2-.012,z],[.026,h-y-.012,.029])
        m.box(loop,color,[r,y+.019,z],[.029,.034,.036])
        m.rod(rail,steel,[r,h,z-.018],[r,h,z+.018],.024,8)
        continue
      }
      // Flexible belt wraps around the rail, then enters the rigid ferrule.
      m.tube(strap,modern?0xb1b8b6:0xddd9c5,[[r-.004,y+.05,z],[r-.022,h-.016,z],[r-.02,h+.01,z],
        [r-.01,h+.021,z],[r+.01,h+.021,z],[r+.02,h+.01,z],[r+.022,h-.016,z],[r+.004,y+.05,z]],.006,5)
      m.rod(loop,color,[r,y+.003,z],[r,y+.069,z],.015,8)
    }
  }
}

function ceiling(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const first=korail(f),modern=moulded(f),y=f.floor,t=g.ceiling
  const plan=saloonProfile(f)!,sideDisplays=doorMonitor(f)
  const metal=plan.trim==='stainless',nine=plan.trim==='nine',gtx=plan.trim==='gtx'
  const legacy=f.code==='K1'&&!modern
  const a=g.cabBack+.035,b=g.back-.04,mid=(a+b)/2,l=b-a
  for(const side of sides){
    const x=side*(gtx?.949:.565)
    m.box(lining,0xd8d9d5,[x,t-.044,mid],[.204,.086,l])
    if(gtx){
      // Inclined diffuser strips above the screens and handrails.
      const n=m.detailed?10:1
      const at=(u:number,z:number):V=>[x+side*u,t-.151-.64*u,z]
      for(let k=0;k<n;k++)m.sheet(light,0xf9fbff,at,-.086,a+k*l/n+.021,.086,a+(k+1)*l/n-.021)
      m.box(rail,steel,at(.091,mid),[.021,.028,l])
    }else if(f.number==='5111'&&m.detailed){
      // Paired fluorescent tubes and individual sockets on the earlier stock.
      for(let n=0;n<10;n++)for(const q of sides){
        const start=a+n*l/10,end=start+l/10
        const lamp=(z:number):V=>[x+q*.039,t-.101,z]
        m.rod(light,0xfffcf2,lamp(start+.04),lamp(end-.04),.017,7)
        m.rod(rubber,0x535659,lamp(start+.006),lamp(start+.042),.02,7)
        m.rod(rubber,0x535659,lamp(end-.042),lamp(end-.006),.02,7)
      }
    }else if(m.detailed&&(metal||nine||modern)){
      // The stainless cars have regularly spaced fluorescent diffusers,
      // with exposed ceiling crossmembers in the intervening gaps.
      const n=nine?13:metal?12:10
      for(let k=0;k<n;k++){
        const z=mix(a,b,(k+.5)/n)
        m.box(rail,0xadadab,[x,t-.09,z],[.172,.018,l/n-.165])
        m.box(light,0xfafcfe,[x,t-.104,z],[.156,.015,l/n-.195])
      }
    }else m.box(light,0xf6faff,[x,t-.092,mid],[.163,.024,l-.02])
    for(const q of sides)m.box(rail,0xdcdedc,[x+q*.091,t-.096,mid],[.015,.023,l])
    if(!gtx)m.box(lining,plan.stripe,[side*.409,t-.023,mid],[modern?.075:metal?.049:.028,.052,l])
    if(!m.detailed)continue
    for(let k=0;k<10;k++){
      const z=mix(a,b,k/10)
      if(!metal&&!nine&&!modern&&!gtx)m.box(rail,0x999ea2,[x,t-.104,z],[.19,.01,.017])
      m.box(rail,0xb6b6b4,[side*.931,t-.016,z],[.52,.028,.014])
    }
    const r=side*.726,h=y+1.91
    m.rod(rail,steel,[r,h,a],[r,h,b],.017,10)
    const supports=metal?12:nine?8:10
    for(let k=0;k<=supports;k++){
      const z=mix(a+.02,b-.02,k/supports)
      if(metal||gtx){
        m.rod(rail,steel,[r,h,z],[r,t-.154,z],.014,7)
        if(side>0&&(!gtx||k%3===1))m.rod(rail,steel,[-r-.057,t-.154,z],[r+.057,t-.154,z],.014,8)
        m.rod(rail,steel,[r,t-.154,z],[r,t,z],.018,8)
      }else{
        const fairing=f.code==='Kc'||f.code==='Ki'
        const mat=nine||plan.trim==='rotem'||fairing?lining:rail
        m.tube(mat,fairing?0xf0efee:steel,[[r,h,z],[r+side*.048,h+.018,z],[side*.885,h+.218,z],[side*.896,t,z]],nine||fairing?.029:.015,9)
      }
      m.rod(rail,steel,[r,h,z-.041],[r,h,z+.041],.027,9)
    }
    if(first){
      korailHandles(m,f,r,a,b)
      continue
    }
    // Each Kb car has 32 straps. Four groups per car start and end with
    // a lower handhold. https://www.ictr.or.kr/main/bbs/bbsMsgDetail.do?bcd=report&msg_seq=1834
    const short=plan.trim==='ic2'
    for(let k=0;k<(short?16:51);k++){
      const z=short?(k<8?-.5:.5)*f.doors[2]+(k%8-3.5)*.369:mix(a,b,(k+.5)/51)
      if(!short&&f.doors.some(d=>Math.abs(d-z)<(gtx?.94:sideDisplays?.44:.28)))continue
      const end=short?(k%8===0||k%8===7):Math.abs(z)>7.75
      const low=h-(end?.261:.153)-(!short&&k%2===1?.054:0)
      const grip=plan.trim==='rotem'&&side<0?0xa22f3b:plan.strap
      const loopShape:UV[]=[[-.014,.004],[.014,.004],[.055,-.061],[.062,-.086],[.057,-.103],[.041,-.111],[-.041,-.111],[-.057,-.103],[-.062,-.086],[-.055,-.061]]
      m.tube(loop,grip,loopShape.map(([u,v])=>[r+.98*u,low+v,z+.19*u]),.0108,8,true)
      const belt=nine||plan.trim==='seohae'||plan.trim==='ic2'?grip:plan.trim==='rotem'?0xe2daca:0xbfc1bc
      m.box(strap,belt,[r,(low+h)/2-.009,z],[.014,h-low-.021,.031])
      m.rod(rail,steel,[r,h,z-.02],[r,h,z+.02],.024,8)
      m.box(loop,grip,[r,low+.005,z],[.037,.036,.034])
    }
  }
  if(!m.detailed){
    if(!legacy&&!sideDisplays)for(const z of [-4.6,4.6]){
      m.box(lining,white,[0,t-.212,z],[1.164,.34,.12])
      for(const q of sides)m.box(gel,0x879aae,[q*.254,t-.227,z],[.466,.27,.126])
    }
    return
  }
  if(gtx)for(const z of [-3.1,3.1]){
    m.rod(lining,white,[0,t-.074,z],[0,t-.121,z],.086,16)
    m.rod(gel,0x394346,[0,t-.121,z],[0,t-.155,z],.048,16)
    m.rod(rubber,0x171a1d,[0,t-.155,z],[0,t-.164,z],.034,12)
  }
  for(let n=0;n<12;n++){
    const z=mix(a,b,(n+.5)/12)
    const vent=l/12*(modern?.19:metal?.39:.91)
    m.box(lining,metal?0xe1e1dc:0xc8c9ca,[0,t-.026,z],[.68,.052,l/12-.014])
    m.box(rubber,0x4b5057,[0,t-.058,z],[.32,.014,vent])
    for(let j=-6;j<=6;j++)m.box(rail,0xacaeac,[j*.024,t-.069,z],[.011,.02,vent-.01])
    if(metal||modern)for(const s of sides)m.box(rail,0x777d7e,[s*.174,t-.054,z],[.009,.009,l/12])
    if(n%3===1)m.rod(lining,0xededec,[.246,t-.062,z],[.246,t-.092,z],.062,14)
  }
  if(sideDisplays){
    for(const z of [-4.6,4.6]){
      m.rod(lining,white,[0,t-.096,z],[0,t-.068,z],.098,14)
      m.rod(rubber,0x273336,[0,t-.132,z],[0,t-.095,z],.052,14,.078)
      m.rod(gel,0x78888e,[0,t-.136,z],[0,t-.131,z],.019,9)
    }
    return
  }
  for(const z of [-4.6,4.6]){
    const y=t-(legacy?.178:.227)
    if(!legacy){
      // Two separate panels in one housing, with an inset central grille.
      const narrow=plan.trim==='rotem'||plan.trim==='incheon'
      const half=narrow?.206:.254,width=narrow?.365:.456,height=narrow?.272:.256
      m.housing(lining,white,[0,y,z],[narrow?1.046:1.164,.351,.12],.028)
      m.box(lining,0xc5cbca,[0,t-.046,z],[.366,.106,.09])
      for(const s of sides){
        const face=flatAt(z+s*.068)
        for(const q of sides){
          const x=q*s*half
          m.box(rubber,0x23262b,[x,y,z+s*.059],[width+.013,height+.018,.013])
          m.sticker(monitor,q<0?screen.doorLcd:screen.doorAd,face,x,y,s*width,height)
          const bolt=s*q*(narrow?.451:.542)
          m.rod(rail,steel,[bolt,y+.11,z+s*.059],[bolt,y+.11,z+s*.068],.009,7)
        }
        for(let n=-2;n<=2;n++)m.box(rubber,0x616364,[n*.006,y,z+s*.061],[.003,.088-Math.abs(n)*.009,.004])
      }
      continue
    }
    m.housing(lining,white,[0,y,z],[1.091,.264,.118],.021)
    m.box(rubber,0x25272b,[0,y,z],[1.015,.207,.124])
    for(const s of sides){
      m.box(rail,steel,[s*.398,t-.051,z],[.031,.116,.064])
      m.sticker(monitor,screen.travel,flatAt(z+s*.064),0,y,s*.988,.181)
      for(let i=-3;i<=3;i++)
        m.box(rubber,0x434547,[s*.524,y+i*.017,z],[.017,.006,.12])
    }
  }
}

function vestibule(m:CoachMesh,f:TrainSpec,g:CarSpace,z:number,side:number){
  const y=f.floor,w=g.half-.112,first=korail(f),modern=moulded(f)
  const at=(v:number)=>flatAt(z+side*v)
  const trim=saloonProfile(f)!.trim
  const steelDoor=trim==='stainless'||trim==='incheon'||f.code==='K1'&&!modern
  const through=modern||trim==='moulded'||trim==='dx'||trim==='gtx'||trim==='ic2'
  const radius=through?.556:steelDoor?.42:.453,wall=modern?0x758395:trim==='gtx'?0x96b0c1:white
  for(const k of sides){
    m.sheet(lining,wall,at(0),k*radius,y,k*w,g.ceiling)
    m.box(rail,steel,[k*radius,y+1.01,z+side*.016],[.046,2.01,.048])
    const centre=k*(first?1.025:through?1.041:.977)
    m.ring(rail,0xbfc4c4,at(.003),centre,y+1.376,.544,.397,.019,.018)
    if(m.detailed){
      const ad=k*side>0?placard.ad0:placard.ad2
      m.sticker(sticker,ad,at(.005),centre,y+1.376,side*.513,.368)
    }
    m.sticker(sticker,placard.accessBar,at(.007),centre,y+1.65,side*.505,.112)
    m.ring(rail,0xaaaeb0,at(.009),k*.982,y+.716,.48,.362,.013,.005)
  }
  m.sheet(lining,wall,at(0),-radius,y+1.992,radius,g.ceiling)
  if(trim==='gtx')gtxEndLed(m,f,side,z)
  else if(trim==='dx'&&m.detailed){
    m.box(rubber,0x444644,[0,y+2.114,z+side*.021],[.392,.225,.036])
    m.sticker(monitor,screen.doorAd,at(.041),0,y+2.114,side*.35,.197)
  }else if(!through||modern){
    if(m.detailed&&f.code!=='K1')m.sticker(monitor,screen.carLabel,at(.012),0,y+2.116,side*.275,.098)
    else m.box(lining,0xd5d6ce,[0,y+2.116,z+side*.008],[.275,.098,.009])
  }
  m.box(rail,steel,[0,y+.009,z],[radius*2,.018,.138])
  if(through){
    // Clear passage into the next coach with ribbed bellows and a segmented sill.
    for(const k of sides){
      m.box(rubber,0x343a3d,[k*(radius-.029),y+1,z],[.046,2,.212])
      for(let n=0;n<5;n++)m.box(rail,0x899390,[k*(radius-.06),y+1,z+n*.039-.079],[.02,2,.012])
    }
    for(let n=0;n<4;n++)m.box(rail,0xb6bbba,[0,y+.013,z+n*.038-.057],[radius*1.82,.015,.033])
  }else if(steelDoor){
    // A sliding end door has a single high window and sheet metal kick panel.
    m.ring(rail,steel,at(-.024),0,y+1,.829,1.978,.044,.047)
    m.sheet(lining,0xc8cbca,at(-.019),-.37,y+.036,.37,y+.86)
    m.sheet(lining,0xc8cbca,at(-.019),-.37,y+1.7,.37,y+1.953)
    for(const s of sides)m.sheet(lining,0xc8cbca,at(-.019),s*.24,y+.86,s*.37,y+1.7)
    m.ring(rubber,0x30343a,at(-.017),0,y+1.28,.535,.891,.078,.037)
    m.round(window,0x436366,at(-.015),0,y+1.28,.472,.826,.05)
    const handle=(d:number,h:number)=>at(d)(.315*side,y+h)
    m.tube(rail,steel,[handle(-.02,.75),handle(.034,.75),handle(.045,.765),handle(.045,1.108),handle(.034,1.125),handle(-.02,1.125)],.013,8)
  }else{
    // Tinted automatic gangway door, with a low warning band. Keep the
    // aperture transparent so the adjoining coach is visible through it.
    m.ring(rail,steel,at(-.024),0,y+1,.886,1.978,.026,.058)
    m.round(window,0x7aa3a1,at(-.018),0,y+1,.779,1.869,.021)
    for(const [h,w] of [[.689,.094],[1.182,.028]])m.sheet(gel,0x9fafa9,at(-.014),-.385,y+h-w/2,.385,y+h+w/2)
    m.box(rail,steel,[side*.407,y+.993,z+side*.017],[.085,.16,.061])
    m.rod(gel,0x459d77,at(.049)(side*.407,y+.993),at(.053)(side*.407,y+.993),.024,9)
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

// The wheelchair space replaces an end bank only on selected coaches. Keep
// the ordinary seat banks and equipment in the shared middle-car model.
export function individualEndBay(m:CoachMesh,f:TrainSpec,g:CarSpace,car:number){
  if(f.code==='Ko')return gtxEndBay(m,f,g,car)
  if(f.code!=='K3')return
  const a=f.doors.at(-1)!+f.doorWidth/2+.088,b=g.back-.14,mid=(a+b)/2
  // Four wireless cradles in cars 1, 4, 7 and 10. Side estimated.
  // https://www.khan.co.kr/article/202202141014001
  if(car%3!==0){
    m.sticker(sticker,placard.accessBar,(u,v)=>[.121-g.half,f.floor+v,mid+u],0,1.357,-.476,.105)
    return bench(m,f,-1,a,b,true)
  }
  const y=f.floor,z=g.back-.031,cx=-.993
  const at=(v:number)=>flatAt(z-v)
  m.housing(lining,0xc2c9cd,[cx,y+.714,z-.013],[.452,.269,.027],.024)
  m.round(rubber,0x30363f,at(.029),cx,y+.714,.408,.216,.013)
  for(const row of sides)for(const column of sides){
    const u=cx+column*.111,v=y+.714+row*.048
    m.round(rubber,0x11161b,at(.031),u,v,.14,.064,.007)
    m.box(rail,0x74848f,[u,v-.029,z-.04],[.1,.008,.025])
    for(const sign of sides)m.rod(light,sign===1?0x4db69d:0x682732,
      at(.032)(u+sign*.006,v-.039),at(.036)(u+sign*.006,v-.039),.0025,6)
    m.rod(rail,steel,at(.028)(cx+column*.207,y+.714+row*.105),
      at(.033)(cx+column*.207,y+.714+row*.105),.005,6)
  }
  const pad=(d:number,h:number,u:number):V=>[d-g.half,y+h,mid+u]
  m.housing(upholstery,0x378bb6,pad(.168,.642,0),[.087,.289,1.18],.036,'x')
  m.tube(rail,steel,[pad(.115,.835,-.689),pad(.226,.835,-.689),pad(.246,.835,-.669),
    pad(.246,.835,.669),pad(.226,.835,.689),pad(.115,.835,.689)],.016,9)
  m.sticker(sticker,placard.access,(u,v)=>pad(.122,v,u),0,1.357,-.313,.156)
}

export function seoulSaloon(m:CoachMesh,f:TrainSpec,g:CarSpace,cab:boolean){
  const y=f.floor,w=g.half-.11,plan=saloonProfile(f)!
  const floor=topAt(y+.002),aisle=plan.width
  m.sheet(vinyl,plan.aisle,floor,-aisle,g.cabBack,aisle,g.back)
  for(const s of sides){
    m.sheet(vinyl,plan.border,floor,s*aisle,g.cabBack,s*w,g.back)
    for(const z of f.doors){
      m.sheet(vinyl,0xe6b332,topAt(y+.005),s*(w-.03),z-f.doorWidth/2,s*w,z+f.doorWidth/2)
    }
    const edge=f.doorWidth/2+.088
    for(let i=0;i<f.doors.length-1;i++)bench(m,f,s,f.doors[i]+edge,f.doors[i+1]-edge)
    if(s===1||f.code!=='Ko'&&f.code!=='K3')bench(m,f,s,f.doors.at(-1)!+edge,g.back-.14,true)
    if(!cab)bench(m,f,s,g.cabBack+.14,f.doors[0]-edge,true)
  }
  ceiling(m,f,g)
  vestibule(m,f,g,g.back-.031,-1)
  if(!cab)vestibule(m,f,g,g.cabBack,1)
}
