import type {TrainSpec} from './fleet'
import {CoachMesh,flatAt,gel,lining,pane,rail,rubber,sideAt,sides,sticker,upholstery,
  type Finish,type V,type UV} from './geometry.ts'
import {pan,back} from './cushion-data.ts'
import {placard} from './printing.ts'
import {seatKind,seatColour,saloonProfile} from './saloon-profile.ts'

const stainless=0xc7c8c8
const brushed:Finish=[.38,.72,.54,2]
const trimMetal:Finish=[.54,.48,.28,2]
const pressed:UV[]=[[.126,.327],[.554,.327],[.573,.331],[.587,.343],[.604,.372],
  [.61,.414],[.601,.438],[.578,.452],[.524,.454],[.394,.432],[.309,.431],[.263,.444],
  [.234,.479],[.214,.548],[.191,.684],[.174,.79],[.159,.815],[.126,.818]]
const ninety:UV[]=[[.12,.249],[.31,.263],[.509,.312],[.628,.376],[.66,.428],[.645,.49],
  [.561,.58],[.427,.682],[.271,.749],[.12,.777]]
const roundEnd:UV[]=[[.12,.136],[.298,.136],[.458,.172],[.548,.225],[.602,.297],[.629,.397],
  [.629,.507],[.599,.612],[.542,.673],[.446,.734],[.302,.791],[.12,.825]]
// Seohae's flat lower face wraps around a suspended heating unit. A glass
// panel fills the space between the handrail and the white moulding.
const seohaeEnd:UV[]=[[.12,.138],[.356,.138],[.481,.159],[.568,.203],[.621,.28],
  [.634,.368],[.634,.492],[.525,.492],[.46,.51],[.412,.55],[.277,.713],[.215,.75],[.12,.75]]
const metroEnd:UV[]=[[.121,.124],[.322,.126],[.449,.16],[.553,.204],[.609,.265],[.624,.345],
  [.624,.512],[.591,.539],[.486,.556],[.322,.568],[.214,.62],[.12,.716]]
const subwayEnd:UV[]=[[.12,.202],[.296,.202],[.503,.26],[.62,.34],[.628,.45],
  [.54,.463],[.424,.492],[.3,.544],[.217,.609],[.12,.766]]

export function maternityMark(m:CoachMesh,f:TrainSpec,s:number,z:number){
  const half=f.width/2
  m.sticker(sticker,placard.maternityFloor,(u,v)=>[s*(half-.828-v),f.floor+.006,z-s*u],0,0,.432,.362)
  m.sticker(sticker,placard.maternity,sideAt(s*(half-.124)),z,f.floor+1.109,s*.292,.305)
}

// Profile drawings use depth from the outer skin and height above the
// finished floor. Long-bench measurements and passenger centres share the
// same pitch, even if the doorway has wider pockets on an end car.
export function shapedBench(m:CoachMesh,f:TrainSpec,s:number,mid:number,priority:boolean){
  const plan=saloonProfile(f)!
  const {trim,pitch}=plan,count=priority?(trim==='ic2'&&s<0?2:3):plan.count
  const width=count*pitch,a=mid-width/2,b=mid+width/2
  const rotem=trim==='rotem',metal=trim==='stainless',nine=trim==='nine',dx=trim==='dx'
  const central=f.code==='Kc',seohae=trim==='seohae'
  const inner=metal&&f.code==='K6'
  const seat=priority?plan.priority:plan.seat
  const tint=(i:number)=>seatColour(plan,seatKind(f,s,mid,i,priority))
  const point=(d:number,h:number,z:number):V=>[s*(f.width/2-d),f.floor+h,z]
  const mount=metal&&!inner
  m.box(rail,0x898c8e,point(.346,.315,mid),[.452,.052,width])
  m.box(rubber,0x555454,point(.325,.171,mid),[.381,.262,mount?width-.06:width*.58])
  if(!m.detailed){
    const finish=metal?brushed:upholstery
    for(let i=0;i<count;i++){
      const z=a+(i+.5)*pitch
      m.box(finish,tint(i),point(.36,.402,z),[.481,.109,pitch])
      m.box(finish,tint(i),point(.17,.61,z),[.094,.409,pitch])
    }
    for(const z of [a-.026,b+.026]){
      m.box(lining,0xe2e2db,point(.347,.408,z),[.444,.328,.042])
      m.rod(rail,stainless,point(.594,.475,z),point(.55,1.756,z),.016,5)
    }
    return
  }
  const length=mount?width-.04:width*.592
  m.box(brushed,0x858785,point(.52,.176,mid),[.016,.293,length])
  if(mount){
    m.box(rail,0xc5c3bd,point(.529,.036,mid),[.027,.016,length])
    m.box(rail,0xaeada8,point(.533,.294,mid),[.023,.034,length])
    for(let i=1;i<count;i++)m.box(trimMetal,0x717272,point(.529,.168,a+i*pitch),[.003,.224,.006])
  }else{
    for(let i=0;i<6;i++)m.box(rail,0xbabebf,point(.538,.092+i*.027,mid),[.024,.012,length-.065])
  }
  for(let i=0;i<count;i++){
    const z=a+(i+.5)*pitch
    const pink=seatKind(f,s,mid,i,priority)==='maternity'
    if(metal){
      // A continuous pressed stainless shell. The rounded valleys are
      // shallow enough for the highlights to flow across seat boundaries.
      const rib=(u:number,j:number)=>{
        const [d,h]=pressed[j]
        const rise=.016*Math.sin(Math.PI*u*.5)**4
        return point(d+(j>=12&&j<17?rise:0),h+(j>=7&&j<=12?rise:0),z+pitch*u*.5)
      }
      // Share the tangent at each fold instead of reflecting the lights
      // in four broad, flat faces. The raised lips meet horizontally.
      const last=pressed.length-1
      m.patch(pink?lining:brushed,tint(i),(u,v)=>{
        const t=v*last,j=Math.min(last-1,Math.floor(t))
        const lo=rib(u*2-1,j),hi=rib(u*2-1,j+1)
        return [lo[0]+(t-j)*(hi[0]-lo[0]),lo[1]+(t-j)*(hi[1]-lo[1]),lo[2]]
      },6,last)
      m.quad(brushed,seat,rib(-1,last),rib(-1,0),rib(1,0),rib(1,last))
    }else{
      const colour=!pink&&dx&&(s>0?i<2:i>=count-2)?plan.priority:tint(i)
      for(const part of [pan,back])m.upholsteredPad(part,colour,s,f.width/2,f.floor,z-pitch/2,z+pitch/2)
    }
    if(pink)maternityMark(m,f,s,z)
  }
  const ledge=!dx&&trim!=='ic2'&&(!nine||priority||Math.abs(mid)<.01)
  for(const q of sides){
    const edge=q>0?b:a
    const curve=rotem?subwayEnd:metal||dx?metroEnd:nine?ninety:seohae?seohaeEnd:roundEnd
    const at=(u:number)=>(d:number,h:number)=>point(d,h,edge+q*u)
    const wall=at(.052)
    for(const u of [0,.052])m.fill(rotem||dx?brushed:lining,rotem||dx?stainless:0xe6e5e2,at(u),curve)
    m.loft(rotem||dx?rail:lining,rotem||dx?stainless:0xd5d4d2,curve.map(([d,h])=>at(0)(d,h)),curve.map(([d,h])=>wall(d,h)),true)
    if(metal||rotem)m.tube(rail,stainless,curve.map(([d,h])=>at(.044)(d,h)),.012,6,true)
    if(trim==='regional'||seohae)m.sticker(sticker,placard.korail,flatAt(edge+q*.054),wall(.359,0)[0],f.floor+(seohae?.361:.438),q*.239,.061)
    if(central||seohae){
      const pole=at(.024)
      const z=edge+q*.024
      if(central){
        // A single bowed upright terminates beside the backlit transom
        // on the 321000 cars. See https://youtu.be/4-ifhbEqvrk?t=16
        m.tube(rail,stainless,[pole(.609,.438),pole(.624,.548),pole(.687,.964),pole(.693,1.151),
          pole(.659,1.354),pole(.583,1.567),pole(.458,1.786),pole(.325,2.102)],.0155,10)
        m.rod(rail,stainless,pole(.325,2.102),pole(.295,2.102),.035,9)
      }else{
        m.tube(rail,stainless,[pole(.604,.45),pole(.621,1.146),pole(.61,1.326),pole(.552,1.53),
          pole(.484,1.697),pole(.483,1.76)],.016,9)
        m.fill(pane,0x9aa9ad,(d,h)=>point(d,h,z),[[.136,.75],[.264,.722],[.456,.506],
          [.607,.489],[.607,1.156],[.136,1.156]])
        m.rod(rail,stainless,pole(.119,1.168),pole(.62,1.168),.016,8)
      }
    }else if(metal){
      const railAt=at(.032)
      m.tube(rail,stainless,[railAt(.605,.443),railAt(.585,.586),railAt(.52,.675),railAt(.421,.742),railAt(.328,.76),railAt(.124,.76)],.017,9)
      m.rod(rail,stainless,railAt(.468,.737),railAt(.468,1.748),.016,9)
      m.rod(rail,stainless,railAt(.121,1.057),railAt(.468,1.057),.015)
      if(inner)m.rod(rail,stainless,railAt(.256,.75),railAt(.256,1.057),.013)
    }else{
      const upright=at(.023)
      const start=rotem?.442:.472
      const bend=nine?.734:.664
      m.tube(rail,stainless,[upright(.593,start),upright(.618,.604),upright(bend,.988),
        upright(bend-.019,1.284),upright(bend-.084,1.537),upright(.485,1.76)],.016,10)
      if(rotem||nine||dx||trim==='incheon'||trim==='ic2')m.rod(rail,stainless,upright(.122,.786),upright(bend-.02,.719),.014)
      if(dx)m.rod(rail,stainless,upright(.122,1.06),upright(bend,1.06),.014)
      if(rotem)m.tube(gel,0xe7c733,[upright(bend,1.031),upright(bend-.019,1.284),upright(bend-.062,1.449)],.019,8)
      if(!ledge){
        const railDepth=f.width/2-.726
        m.tube(rail,stainless,[upright(.485,1.76),upright((.485+railDepth)/2,1.867),upright(railDepth,1.91)],.015)
      }
    }
    if(ledge)m.rod(rail,stainless,wall(.118,1.76),wall(.494,1.76),.016,8)
  }
  if(!priority&&!metal&&trim!=='incheon'&&trim!=='ic2'){
    // 2 + 3 + 2 bays. Some regional sets have just one divider.
    const breaks=f.code==='Kf'?[]:dx?[s>0?2:5]:f.code==='Kc'?[s>0?3:4]:trim==='seohae'?[3]:[2,5]
    for(const k of breaks){
      const at=(d:number,h:number)=>point(d,h,a+k*pitch)
      const x=nine||central||seohae?.724:.694
      const top=nine||dx||central||seohae
      m.tube(rail,stainless,[at(.438,.32),at(.604,.312),at(.646,.333),at(.676,.389),
        at(x,.969),at(x-.026,1.355),at(top?.705:.55,1.764),at(top?.834:.487,top?1.91:1.764)],.015,9)
    }
  }
  if(ledge){
    m.rod(rail,stainless,point(.484,1.76,a-.06),point(.484,1.76,b+.06),.02,9)
    if(seohae)m.box(lining,0xe6e5df,point(.306,1.762,mid),[.364,.023,width+.12])
    else for(let k=0;k<(central?9:6);k++){
      const d=.14+k*(central?.038:.056)
      m.rod(rail,stainless,point(d,1.76,a-.06),point(d,1.76,b+.06),.009,6)
    }
  }
  // A single inclined advertising box per bay. Korean commuter cars use
  // larger panels here than the narrow repeated paper cards in the Tokyo set.
  const slot=(d:number)=>(u:number,v:number)=>point(.148+v*.46+d,1.797+v,mid+s*u)
  m.sheet(lining,0xe2e3e0,slot(0),-width/2,0,width/2,.431)
  if(!priority){
    const offset=!rotem&&s>0?3:0
    const id=offset+(mid*s<-.1?0:mid*s>.1?2:1)
    const ad=placard['ad'+id]
    const span=central||seohae?.635:.819
    m.ring(rail,0xabb0ae,slot(.006),0,.203,span+.019,.321,.009,.009)
    m.sticker(sticker,ad,slot(.008),0,.203,span,.302)
    if(central||seohae){
      for(const q of sides){
        const z=q*width*.332
        m.ring(rail,0xb6b6b2,slot(.005),z,.203,.609,.305,.014,.006)
        m.round(lining,0xe8e8e6,slot(.006),z,.203,.597,.293,.01)
      }
    }
  }
}
