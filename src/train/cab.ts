import {metroGrip} from './line2-controls.ts'
import {openEnd} from './automated'
import {metroConsole} from './metro-desk.ts'
import {metroDesk} from './metro-display.ts'
import {Vector3} from 'three'
import type { TrainSpec } from './fleet'
import {
  CoachMesh, alloy, board, chrome, control, desk, flatAt, light, monitor, rail, rubber, sideAt, sides, topAt,
  trim, upholstery, type V, type Surface
} from './geometry'
import {placard,screen} from './printing'
import {drivingSide} from './nose'
import {cabFittings} from './fittings'
import type {CarSpace} from './shell'

const dark=0x171e24
const rubberBlack=0x191b1c
const stainless=0xc1c7c6
const panel=0x373e43
const ivory=0xd4ceb8
const bolt=0xbcbcb2

export function cabPosition(f:TrainSpec){
  if(openEnd(f.code))return new Vector3(0,f.floor+1.394,-f.length/2+1.31)
  if(f.code.startsWith('K'))return new Vector3(-f.width*.129,f.floor+1.39,-f.length/2+1.819)
  return new Vector3(-f.width*.215*drivingSide(f),f.floor+1.357,-f.length/2+1.631)
}
export function masterPosition(f:TrainSpec){
  return new Vector3(cabPosition(f).x-.022,f.floor+(f.code.startsWith('K')?.725:.704),-f.length/2+.896)
}
export function masterHandle(m:CoachMesh,seoul=false,two=false) {
  if(two)return metroGrip(m)
  if(seoul){
    m.rod(chrome,0x606873,[0,0,0],[0,.167,0],.012,14)
    m.rod(trim,dark,[0,.008,0],[0,.118,0],.016,14,.01)
    m.rod(rubber,rubberBlack,[-.074,.154,0],[.072,.154,0],.026,24)
    for(const d of sides){
      m.rod(rail,0x8b8c8e,[d*.066,.154,0],[d*.071,.154,0],.027,18)
      m.rod(trim,0x222329,[d*.071,.154,0],[d*.083,.154,0],.026,18,.018)
    }
    return
  }
  m.housing(alloy,0x707474,[0,.072,0],[.052,.155,.037],.005)
  m.housing(trim,dark,[0,.098,.02],[.033,.112,.012],.003)
  m.housing(trim,0x292d30,[0,.153,0],[.076,.071,.063],.012)
  m.rod(rubber,rubberBlack,[-.113,.179,0],[.112,.179,0],.03,24)
  for(const d of sides){
    m.rod(chrome,0xb7b3a7,[.092*d,.179,0],[.101*d,.179,0],.031,12)
    m.rod(trim,0x43494d,[.11*d,.179,0],[.116*d,.179,0],.027,12)
    m.rod(trim,0x293039,[.115*d,.179,0],[.12*d,.179,0],.026,16,.021)
    for(let j=0;j<8;j++){
      const x=d*(.039+j*.006)
      m.rod(rubber,0x242629,[x,.179,0],[x+d*.002,.179,0],.0308,16,.0308,false)
    }
    m.rod(chrome,0x909493,[d*.022,.146,.029],[d*.022,.146,.034],.0043,7)
  }
  m.housing(control,0x62676b,[0,.205,.001],[.139,.014,.025],.006,'y')
  m.housing(rail,0x9a9b97,[0,.208,.001],[.125,.012,.017],.004,'y')
}
/** Slanted monitor bezel, raised screw heads and hardware buttons. */
function instrument(m:CoachMesh,center:number,floor:number,front:number,label:string,silver=false){
  const face=(dx:number,dy:number,d=0):V=>[center+dx,floor+.908+dy,front+.615-.402*dy+d]
  const layer=(d:number):Surface=>(x,y)=>face(x,y,d)
  m.round(desk,0x121718,layer(.008),0,0,.496,.346,.009)
  m.ring(trim,0x5d6060,layer(.009),0,0,.49,.34,.012,.008,layer(.016))
  m.ring(control,silver?0xbac1c4:0x202225,layer(.016),0,0,.475,.325,.008,.022,layer(.023))
  m.ring(trim,0x131718,layer(.023),0,0,.431,.281,.004,.008,layer(.018))
  m.card(monitor,screen[label],face(-.208,.133,.018),face(.208,.133,.018),face(.208,-.133,.018),face(-.208,-.133,.018))
  for(const d of sides)for(const v of sides){
    m.rod(rubber,0x0e1113,face(d*.226,v*.148,.021),face(d*.226,v*.148,.024),.0062,10)
    m.rod(alloy,bolt,face(d*.226,v*.148,.023),face(d*.226,v*.148,.025),.0046,8)
    m.rod(rubber,dark,face(d*.226-.0022,v*.148,.025),face(d*.226+.0022,v*.148,.025),.00084,4)
  }
  for(let i=0;i<8;i++){
    const x=-.15+i*.041
    m.housing(control,i===2?0xca9b54:0x6d7376,face(x,-.153,.025),[.029,.012,.008],.002,'z',2)
  }
}
// Auxiliary air gauges, switch bank and radio keypad on the extended desk.
function seoulPanel(m:CoachMesh,x:number,y:number,z:number,color:number,cctv:boolean){
  if(cctv){
    // The outboard fascia turns towards the driver and leans back.
    const face=(depth:number):Surface=>(u,v)=>[x-.046+.886*u+.09*v,y+.932+.981*v,z+.797+.464*u-.173*v+depth]
    m.housing(desk,color,[x,y+.856,z+.535],[.539,.439,.315],.026)
    m.round(control,0x26292f,face(-.012),0,0,.494,.335,.019)
    m.ring(trim,0x101218,face(-.009),0,0,.416,.266,.012,.008)
    for(const a of sides)for(const b of sides)
      m.rod(chrome,bolt,face(-.012)(a*.223,b*.142),face(-.006)(a*.223,b*.142),.006,8)
    m.loft(desk,color,[face(-.012)(-.246,.146),face(-.012)(.246,.146),face(-.012)(.246,-.146)],
      [[x-.264,y+1.064,z+.491],[x+.259,y+1.064,z+.491],[x+.259,y+.786,z+.491]])
  }else{
    m.housing(desk,color,[x,y+.864,z+.593],[.536,.464,.358],.027)
    m.housing(control,0x1b242a,[x,y+.941,z+.779],[.504,.266,.048],.014)
    for(const side of sides){
      const cx=x+side*.119,cy=y+.944
      const face=(angle:number,r:number,depth:number):V=>[cx+Math.cos(angle)*r,cy+Math.sin(angle)*r,z+depth]
      m.rod(trim,0x090d10,face(0,0,.798),face(0,0,.823),.106,32)
      m.rod(chrome,stainless,face(0,0,.822),face(0,0,.83),.096,32)
      m.rod(board,0xefeadd,face(0,0,.829),face(0,0,.832),.089,32)
      for(let i=0;i<=40;i++){
        const angle=Math.PI*(1.22-i*.036)
        m.rod(rubber,0x222929,face(angle,.08,.834),face(angle,i%5?.074:.063,.834),.0014,4)
      }
      m.rod(control,0xaa201c,face(0,0,.837),face(side>0?.81:2.44,.072,.837),.003,6)
      m.rod(trim,dark,face(0,0,.835),face(0,0,.84),.008,8)
    }
  }
  m.housing(desk,color,[x,y+.65,z+.907],[.546,.13,.38],.014)
  for(let i=0;i<5;i++)for(let j=0;j<3;j++){
    m.box(control,0x1b2428,[x-.172+i*.057,y+.719,z+.819+.071*j],[.052,.016,.059])
    m.box(i===j?light:control,i===j?0x85c8ad:0x919b96,[x-.172+i*.057,y+.734,z+.819+.071*j],[.037,.015,.034])
  }
  m.rod(rubber,dark,[x+.163,y+.715,z+.933],[x+.163,y+.76,z+.933],.062,18)
  m.rod(control,0xbd2e22,[x+.163,y+.758,z+.933],[x+.163,y+.808,z+.933],.046,18)
}

export function driverCab(m:CoachMesh,f:TrainSpec,g:CarSpace,unoccupied=false){
  const b=f.floor,z=-f.length/2,d=drivingSide(f),x=cabPosition(f).x
  const body=f.code.startsWith('K')?0x33353d:f.code==='G'?0x676959:f.code==='N'?0x978c7c:0x5b6265
  const L=x-.614,R=x+.614
  // An equipment pedestal under the console, then a single radiused main fascia.
  m.box(desk,0x343934,[x,b+.376,z+.563],[1.19,.741,.224])
  const crossSection:[number,number][]=[
    [.425,.527],[.975,.527],[1.003,.536],[1.017,.551],[1.021,.664],[1.011,.689],[.993,.705],
    [.737,.707],[.701,.717],[.696,.729],[.537,1.093],[.501,1.11],[.452,1.101],[.437,1.029],[.423,.769]
  ]
  const sidePanel=(a:number)=>crossSection.map(([u,v]):V=>[a,b+v,z+u])
  m.loft(desk,body,sidePanel(L),sidePanel(R),true)
  for(const a of [L,R])m.fill(desk,body,(u,v)=>[a,b+v,z+u],crossSection)
  m.quad(desk,panel,[L+.022,b+.728,z+.692],[R-.022,b+.728,z+.692],[R-.022,b+1.086,z+.545],[L+.022,b+1.086,z+.545])
  m.box(rubber,0x202527,[x,b+1.102,z+.512],[1.244,.029,.071])
  m.box(control,0x333839,[x,b+.665,z+1.021],[1.207,.013,.011])
  if(unoccupied){
    m.box(rubber,0x242a31,[x,b+.819,z+1.594],[.46,.77,.083])
    m.box(desk,0x4b4d4f,[d*(g.half-.298),b+.619,z+.69],[.299,1.19,.481])
    return
  }
  if(metroDesk(f.code))return metroConsole(m,x,b,z,f.code==='K6',f.code==='K2')
  if(f.code.startsWith('K')){
    const modern=f.number.startsWith('312')||f.code!=='K1'
    const gauge=x-.446,consoleX=modern?x+.005:x+.378
    instrument(m,consoleX,b,z,'consist',modern)
    instrument(m,modern?x-.449:x-.064,b,z,'speed')
    if(!modern){
      m.box(desk,body,[x-.719,b+.839,z+.621],[.294,.45,.305])
      m.housing(control,0x12171f,[x-.699,b+.918,z+.781],[.335,.249,.036],.013)
      m.housing(trim,0x233944,[x-.699,b+.918,z+.802],[.305,.222,.01],.009)
    }
    const bank=modern?x+.398:x-.452
    m.housing(control,0x191922,[bank,b+.917,z+.642],[.248,.324,.086],.015)
    for(let row=0;row<3;row++)for(let col=0;col<3;col++){
      const xx=bank+(col-1)*.07,y=b+1.015-row*.093
      m.rod(chrome,stainless,[xx,y,z+.68],[xx,y,z+.696],col?.018:.03,16)
      m.rod(col===0||row===2?light:control,[0x26b186,0xc92325,0xf0c22d][row],[xx,y,z+.695],[xx,y,z+.702],col?.013:.023,16)
      m.box(board,0xdeded7,[xx,y-.037,z+.686],[.032,.009,.002])
    }
    const cctv=f.code==='K1'&&modern
    seoulPanel(m,x+.89,b,z,body,cctv)
    if(cctv){
      const left=x-.804
      m.housing(desk,body,[left,b+.85,z+.632],[.376,.441,.236],.029)
      m.housing(control,0x171a21,[left,b+.926,z+.751],[.348,.244,.017],.014)
      const face=(angle:number,r:number,h:number):V=>[left-.075+r*Math.cos(angle),b+.932+r*Math.sin(angle),z+h]
      m.rod(chrome,stainless,face(0,0,.758),face(0,0,.786),.076,32)
      m.rod(board,0x34363c,face(0,0,.786),face(0,0,.789),.069,32)
      for(let i=0;i<31;i++){
        const a=Math.PI*(1.22-i*.048)
        m.rod(board,ivory,face(a,.063,.79),face(a,i%5?.058:.052,.79),.001,5)
      }
      m.rod(control,0xff852e,face(0,0,.793),face(2.51,.052,.793),.002,7)
      for(let i=0;i<3;i++){
        const y=b+.996-i*.069
        m.housing(rail,bolt,[left+.081,y,z+.765],[.119,.053,.021],.003)
        m.box(rubber,dark,[left+.081,y,z+.778],[.106,.041,.007])
        for(let j=0;j<3;j++)m.box(light,0xdf3726,[left+.058+j*.024,y,z+.783],[.013,.003,.002])
      }
    }
    m.housing(control,0x131920,[x,b+.71,z+.867],[1.16,.014,.284],.009,'y')
    for(let j=0;j<14;j++){
      const cx=x-.319+j*.045
      m.box(rail,stainless,[cx,b+.76,z+.717],[.041,.046,.012])
      m.box(j%3?control:light,[0xc08d19,0xdb3533,0x25864c,0xebb327][j%4],[cx,b+.764,z+.728],[.033,.031,.012])
    }
    for(let j=0;j<5;j++)for(let k=0;k<2;k++){
      const cx=gauge+.025+j*.056,zz=z+.805+k*.085
      m.rod(chrome,bolt,[cx,b+.718,zz],[cx,b+.749,zz],.022,16)
      m.rod(control,[0x939397,0xdd2929,0x29965e,0xd2ac30,0x34926b][j],[cx,b+.748,zz],[cx,b+.757,zz],.018,16)
      m.box(board,ivory,[cx,b+.72,zz+.028],[.028,.002,.009])
    }
    m.sticker(board,f.code==='K1'?placard.cabNumber:placard.ad3,topAt(b+.723),x-.304,z+.971,.148,-.04)
    m.box(chrome,bolt,[x-.019,b+.721,z+.873],[.085,.007,.24])
    m.box(rubber,dark,[x-.019,b+.727,z+.873],[.066,.006,.23])
    m.rod(chrome,bolt,[x+.109,b+.717,z+.886],[x+.109,b+.795,z+.877],.007,8)
    m.rod(rubber,dark,[x+.109,b+.792,z+.877],[x+.109,b+.816,z+.875],.021,12)
    for(let i=0;i<4;i++)for(let j=0;j<3;j++){
      m.box(control,0x353537,[x+.231+i*.041,b+.725,z+.805+j*.064],[.039,.01,.052])
      m.box(light,i===3&&j===2?0xcc2a2d:0x47b57b,[x+.231+i*.041,b+.737,z+.805+j*.064],[.026,.01,.026])
    }
    const a=x+(modern?.438:-.34)
    const mic=(t:number):V=>[a-.117*t*t,b+.749+t*.425,z+.922-.07*t]
    m.housing(trim,dark,mic(0),[.065,.057,.063],.008)
    for(let i=0;i<36;i++)m.rod(rubber,i%2?0x35383d:0x232528,mic(i/36),mic((i+1)/36),.008,8)
    m.rod(chrome,bolt,mic(1),mic(1.04),.019,12)
    m.rod(rubber,dark,mic(1.02),mic(1.135),.021,14)
    m.rod(chrome,bolt,mic(1.13),mic(1.14),.021,14)
    m.box(desk,body,[x,b+.235,z+1.55],[.332,.445,.359])
    m.housing(upholstery,0x326dac,[x,b+.478,z+1.536],[.503,.091,.47],.041)
    m.housing(upholstery,0x326dac,[x,b+.824,z+1.876],[.51,.694,.098],.045)
    return
  }
  instrument(m,x-.298,b,z,'speed')
  instrument(m,x+.269,b,z,'consist')
  m.box(desk,0x191f22,[x-.013,b+.864,z+.658],[.053,.182,.039])
  for(let j=0;j<6;j++){
    const y=b+.927-j*.024
    m.box(j===0||j===4?light:control,[0x72e8a3,0x382e21,0x544f3b,0x3c2826,0xe3a94c,0x131e27][j],[x-.013,y,z+.68],[.032,.011,.007])
  }
  // Throttle scale and instrument legends occupy the shallow horizontal shelf.
  const base=b+.711
  cabFittings(m,x,z,b,d)
  m.sticker(board,placard.cabStrip,topAt(base+.003),x+.315,z+.846,.411,-.126)
  for(let j=0;j<8;j++){
    const v=x+.138+j*.051,zz=z+.879
    m.box(rubber,0x262b2c,[v,base+.006,zz],[.035,.009,.031])
    const color=j===2?0xab2c1e:j===4?0x2c9945:0xe4e3d2
    m.rod(control,color,[v,base+.013,zz],[v,base+.039,zz+(j%3===0?.009:-.008)],.009,7)
  }
  for(const a of [L+.038,R-.038]){
    for(const zz of [z+.763,z+.976])m.rod(chrome,bolt,[a,base-.004,zz],[a,base+.002,zz],.007,6)
    m.rod(trim,bolt,[a,b+.605,z+1.01],[a,b+.605,z+1.02],.009,7)
  }
  for(let j=0;j<3;j++){
    const p=x-.197-j*.061
    m.rod(trim,0x202323,[p,base,z+.821],[p,base+.014,z+.821],.024,10)
    m.rod(control,[0x379764,0x454947,0xaf3528][j],[p,base+.012,z+.821],[p,base+.025,z+.821],.017,10)
  }
  m.box(rubber,dark,[x-.397,base+.023,z+.875],[.037,.054,.106])
  m.rod(trim,0x383939,[x-.396,base+.015,z+.844],[x-.396,base+.091,z+.866],.011,8)
  m.rod(rubber,0x21292c,[x-.429,base+.091,z+.866],[x-.358,base+.091,z+.866],.014,9)
  m.rod(control,0xe8dcc4,[x+.321,b+.613,z+1.015],[x+.321,b+.613,z+1.032],.021,10)
  m.rod(control,0xe8dcc4,[x+.391,b+.613,z+1.015],[x+.391,b+.613,z+1.032],.021,10)
  // Driver's seat, under-console pedals and a gooseneck public-address microphone.
  m.box(desk,0x525a5b,[x,b+.219,z+1.47],[.314,.444,.318])
  m.box(upholstery,0x263b50,[x,b+.468,z+1.466],[.472,.101,.429])
  m.box(upholstery,0x253749,[x,b+.755,z+1.713],[.473,.574,.082])
  m.box(upholstery,0x283e51,[x,b+1.062,z+1.711],[.392,.115,.08])
  m.box(rubber,0x172124,[x,b+.069,z+.871],[.673,.074,.291])
  for(const a of sides)m.box(desk,0x5f6361,[x+a*.103,b+.124,z+.897],[.127,.037,.142])
  const mic=x+.551*d
  m.housing(rubber,0x202526,[mic,b+.742,z+.966],[.077,.043,.068],.009,'y')
  m.tube(rail,stainless,[[mic,b+.754,z+.966],[mic,b+.86,z+.953],[mic-d*.019,b+.933,z+.895],[mic-d*.047,b+.953,z+.823]],.0075,8)
  m.rod(trim,0x25272a,[mic-d*.047,b+.953,z+.823],[mic-d*.065,b+.961,z+.793],.014,9)
  for(let i=0;i<5;i++)m.rod(trim,0x656668,[mic-d*(.046+i*.003),b+.953+i*.001,z+.823-i*.005],[mic-d*(.047+i*.003),b+.954+i*.001,z+.822-i*.005],.0146,9)
  // Auxiliary cabinet, grab rails and folded evacuation ladder alongside the desk.
  const a=d*(g.half-.284)
  m.box(desk,0x8b8678,[a,b+.657,z+.628],[.309,1.288,.511])
  m.box(control,0x333a40,[a,b+1.015,z+.898],[.284,.39,.032])
  m.sticker(board,placard.status,flatAt(z+.918),a,b+1.077,.26,.132)
  for(let i=0;i<4;i++)m.rod(control,i===2?0x9a1a14:0x9c9c97,[a+(i-1.5)*.057,b+.95,z+.917],[a+(i-1.5)*.057,b+.95,z+.947],.013,7)
  for(const q of [.212,.735])m.rod(rail,stainless,[d*q,b+.049,z+.397],[d*q,b+.846,z+.397],.023,8)
  for(let i=0;i<5;i++)m.box(alloy,0xa6abb0,[d*.474,b+.115+i*.148,z+.416],[.52,.042,.052])
  for(const q of [.321,.618])m.box(control,0xcfab29,[d*q,b+.396,z+.465],[.032,.674,.024])
  const left=-d*(g.half-.138)
  const intercomZ=z+1.013
  m.housing(desk,0xa4a190,[left,b+1.071,intercomZ],[.052,.807,.371],.021,'x')
  m.housing(trim,0x383d3d,[left+d*.039,b+1.019,intercomZ],[.036,.381,.206],.016,'x')
  m.housing(desk,0xabae9e,[left+d*.058,b+1.019,intercomZ],[.011,.349,.189],.009,'x')
  m.housing(rubber,0x21262a,[left+d*.067,b+1.022,intercomZ+.042],[.016,.299,.091],.012,'x')
  const handset=(p:number,q:number):V=>[left+d*p,b+1.023+q,intercomZ+.044]
  m.tube(rubber,0x161d20,[handset(.077,-.116),handset(.096,-.102),handset(.105,-.08),handset(.108,-.048),
    handset(.108,.064),handset(.105,.089),handset(.093,.109),handset(.077,.12)],.018,10)
  for(const k of sides) {
    m.housing(trim,0x34393a,handset(.079,k*.126),[.049,.064,.068],.012,'x')
    for(let j=0;j<4;j++){
      const p=handset(.105,k*.126+(j-1.5)*.008)
      m.box(rubber,0x14191b,p,[.002,.003,.043])
    }
    for(const j of sides)m.rod(alloy,0x959a94,[left+d*.061,b+1.02+k*.151,intercomZ+j*.081],[left+d*.068,b+1.02+k*.151,intercomZ+j*.081],.005,6)
  }
  m.housing(trim,0x17232a,[left+d*.069,b+1.12,intercomZ-.047],[.014,.058,.071],.003,'x')
  m.box(light,0x62a991,[left+d*.077,b+1.125,intercomZ-.047],[.003,.017,.048])
  for(let j=0;j<4;j++)for(const k of sides)m.housing(control,j===3&&k===1?0xa44231:0x45494c,
    [left+d*.069,b+1.054-j*.037,intercomZ-.047+k*.018],[.012,.023,.026],.003,'x',2)
  for(let j=0;j<6;j++)m.box(rubber,0x232721,[left+d*.067,b+.884+j*.006,intercomZ-.045],[.006,.003,.063])
  m.sticker(board,placard.driver,sideAt(left+d*.029),intercomZ-.009,b+1.329,-d*.211,.086)
  m.ring(trim,0x5d5f5c,sideAt(left+d*.029),intercomZ-.009,b+1.329,.218,.092,.002,.002)
  // Breaker panel mounted above the handset. Each legend belongs to the
  // physical toggle directly above it, with the bank mirrored in the Oedo cab.
  m.housing(desk,0xb3af9c,[left,b+1.596,intercomZ],[.051,.257,.37],.014,'x')
  m.housing(trim,0x757671,[left+d*.025,b+1.596,intercomZ],[.012,.216,.309],.009,'x')
  m.sticker(board,placard.breakers,sideAt(left+d*.032),intercomZ,b+1.596,-d*.286,.194)
  for(let j=0;j<6;j++){
    const u=intercomZ+d*(2.5-j)*.0445,v=b+1.651
    m.housing(rubber,0x15181a,[left+d*.035,v,u],[.013,.042,.035],.003,'x',2)
    m.rod(trim,0x80827e,[left+d*.041,v,u],[left+d*.048,v,u],.0103,7)
    m.rod(control,j===1||j===4?0xa02c25:0x303732,
      [left+d*.046,v,u],[left+d*.068,v+(j===4?-.016:.016),u],.007,8,.009)
  }
  m.box(desk,0x8b8a7b,[left,b+1.794,intercomZ],[.041,.153,.121])
  for(const k of sides)m.rod(chrome,0x888880,[left+d*.02,b+1.694,intercomZ+k*.166],
    [left+d*.03,b+1.694,intercomZ+k*.166],.006,7)
  for(const k of sides)for(const h of [.707,1.431])m.rod(alloy,0x92958f,[left+d*.026,b+h,intercomZ+k*.15],[left+d*.031,b+h,intercomZ+k*.15],.007,8)
  const cable:V[]=[]
  for(let i=0;i<54;i++){
    const t=i/53
    cable.push([left+d*(.076+.007*Math.cos(t*98)),b+.904-.19*Math.sin(Math.PI*t)+.007*Math.sin(t*98),intercomZ+.044-t*.091])
  }
  m.tube(rubber,0x111819,cable,.005,4)
  // Ceiling header and a sliding sun-screen cassette above the windscreen.
  const y=g.ceiling-.125
  m.box(desk,ivory,[0,y,z+.622],[g.half*1.691,.228,.194])
  m.rod(trim,0x393f40,[x-.529,y-.14,z+.684],[x+.529,y-.14,z+.684],.026,9)
  m.box(desk,0x393e3f,[x,y-.164,z+.647],[1.047,.057,.027])
  for(const k of sides){
    const u=x+k*.418
    m.housing(trim,0x5c5e59,[u,y-.151,z+.673],[.041,.089,.027],.006)
    m.rod(chrome,0xb2b29b,[u,y-.163,z+.686],[u,y-.163,z+.694],.0065,8)
    m.rod(trim,0x51555a,[u,y-.187,z+.669],[u,y-.218,z+.668],.006,7)
  }
  m.rod(rubber,0x2c3336,[x-.452,y-.218,z+.669],[x+.452,y-.218,z+.669],.009,9)
}
