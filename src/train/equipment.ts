import {woojinGear} from './woojin'
import {rubberEquipment} from './agt.ts'
import type { TrainSpec } from './fleet'
import { CoachMesh, alloy, chrome, enamel, flatAt, paint, rubber, sideAt, sides, tint, trim, type Finish, type V } from './geometry'
import type {CarSpace} from './shell'
const frame=0x3d4446
const dark=0x1d2225
const steel=0x62696b
const light=0xb0b8b9

function couplerDetail(m:CoachMesh,f:TrainSpec,x:number,y:number,z:number){
  const front=flatAt(z)
  m.ring(alloy,0x9e9c93,front,x,y,.317,.236,.023,.025,flatAt(z-.008))
  m.ring(trim,0x45494a,flatAt(z-.009),x,y,.265,.187,.016,.009)
  for(const d of sides){
    for(const k of sides){
      m.rod(trim,0x171d1f,[x+d*.131,y+k*.085,z-.009],[x+d*.131,y+k*.085,z-.016],.0145,10)
      m.rod(alloy,0x90908b,[x+d*.131,y+k*.085,z-.016],[x+d*.131,y+k*.085,z-.02],.008,6)
    }
    const px=x+d*.251
    m.housing(trim,0x64696a,[px,y-.029,z+.188],[.077,.202,.126],.016)
    m.rod(trim,0x7c7c7a,[px,y-.03,z+.112],[px,y-.03,z+.096],.035,9)
    m.rod(alloy,0xa5a5a3,[px,y-.03,z+.098],[px,y-.03,z+.086],.019,6)
    m.rod(trim,0x6c797a,[x,y-.183,z+.149],[px,y-.183,z+.149],.024,8)
    const q=(a:number,b:number,c:number):V=>[d*a+x,y+b,z+c]
    // Compressed-air pipes, gladhands and the restrained jumper cables.
    m.tube(rubber,0x222624,[q(.292,.086,.366),q(.319,-.043,.31),q(.374,-.161,.29),q(.459,-.208,.28),
      q(.556,-.213,.29),q(.623,-.172,.306),q(.651,-.06,.318),q(.66,.083,.26)],.017,7)
    m.rod(trim,0x86817b,q(.669,.037,.261),q(.666,-.033,.295),.033,8)
    m.rod(alloy,0x585d5e,q(.429,.087,.277),q(.436,-.131,.266),.025,7)
    m.rod(enamel,d>0?0x9e3321:0x837b58,q(.427,.037,.268),q(.532,.013,.292),.012,8)
    const a=d*.775
    m.housing(alloy,0x5c6569,[a,y-.041,z+.208],[.223,.176,.117],.011)
    m.round(trim,0x292d2e,flatAt(z+.141),a,y-.039,.173,.119,.012)
    for(let i=0;i<3;i++)m.box(alloy,0x6f797b,[a,y-.067+i*.03,z+.13],[.151,.009,.011])
    for(const k of sides)for(const t of sides)m.rod(alloy,0x8c8c82,[a+k*.096,y-.045+t*.06,z+.141],[a+k*.096,y-.045+t*.06,z+.131],.007,6)
    m.box(trim,0x454d4a,[d*.551,y+.118,z+.284],[.493,.044,.047])
  }
  m.rod(alloy,0x98927f,[x+.011,y,z-.141],[x+.018,y,z-.159],.042,10,.039)
  m.rod(rubber,0x15181a,[x+.018,y,z-.159],[x+.019,y,z-.16],.026,10)
  m.housing(trim,0x686f70,[x,y-.182,z+.053],[.298,.094,.081],.013)
  m.housing(alloy,light,[x,y-.185,z+.009],[.261,.068,.022],.009)
  for(let i=0;i<9;i++)m.box(trim,0x333b3e,[x-.11+i*.0275,y-.185,z-.003],[.011,.035,.006])
  if(f.code==='G'||f.code==='M') {
    for(const d of sides){
      m.box(trim,0x494e4d,[d*1.083,y-.041,z+.497],[.168,.19,.313])
      m.housing(alloy,0x9a9c98,[d*1.083,y-.078,z+.32],[.183,.132,.057],.009)
      m.ring(trim,0x515151,flatAt(z+.287),d*1.083,y-.078,.152,.112,.009,.007)
      for(const k of sides)for(const t of sides)m.rod(trim,0x363939,[d*1.083+k*.065,y-.078+t*.042,z+.29],[d*1.083+k*.065,y-.078+t*.042,z+.283],.008,6)
    }
  }
}

function bogie(m:CoachMesh,f:TrainSpec,z:number){
  const r=f.code==='E'?.305:f.code==='Kk'?.33:.402,width=f.gauge/2+.031
  const spacing=f.code==='E'?.953:1.052, y=f.floor-.326
  const n=m.detailed?22:10
  m.box(trim,frame,[0,y-.06,z],[1.701,.147,.388])
  for(const end of sides) {
    const zz=z+spacing*end
    m.rod(trim,frame,[-width-.12,r,zz],[width+.12,r,zz],.101,8)
    for(const d of sides){
      const x=d*width
      const p=(offset:number):V=>[x+d*offset,r,zz]
      m.rod(trim,0x353a3c,p(-.072),p(.07),r,n)
      m.rod(chrome,steel,p(-.047),p(.076),r+.002,n,r+.002,false)
      m.rod(trim,steel,p(-.078),p(-.048),r+.017,n,r+.006,false)
      m.rod(rubber,0x252728,p(.069),p(.084),r*.778,n)
      m.rod(trim,frame,p(.077),p(.198),r*.433,10)
      m.box(enamel,0x4c5051,[x+d*.167,r,zz],[.196,.204,.349])
      m.rod(trim,steel,p(.225),p(.278),.115,9)
      if(m.detailed){
        for(let i=0;i<6;i++){
          const a=i*Math.PI/3
          m.rod(alloy,0x939a9a,[x+d*.28,r+.074*Math.cos(a),zz+.074*Math.sin(a)],[x+d*.293,r+.074*Math.cos(a),zz+.074*Math.sin(a)],.011,6)
        }
        const near=zz-end*.239
        m.box(trim,0x30393c,[x+d*.155,r+.077,near],[.162,.196,.131])
        m.tube(trim,0x515659,[[x+d*.281,r,zz],[x+d*.289,r-.11,zz-end*.048],[x+d*.298,r-.137,near],[x+d*.281,r+.014,near-end*.14]],.012,5)
      }
    }
  }
  for(const d of sides){
    const x=d*(width+.157)
    m.box(enamel,frame,[x,y-.092,z],[.173,.152,2*spacing+.427])
    m.rod(rubber,0x181a1b,[x,y-.063,z],[x,y+.103,z],.242,11)
    if(m.detailed) {
      for(let j=0;j<4;j++)m.rod(trim,steel,[x,y-.117+j*.051,z],[x,y-.098+j*.051,z],.249,11,.249,false)
      m.rod(trim,0x474847,[x+d*.127,y-.22,z-.623],[x+d*.127,y-.215,z+.617],.042,7)
      m.rod(trim,0x999c99,[x+d*.149,y-.21,z-.142],[x+d*.148,y-.205,z+.217],.059,7)
    }
    if(f.wire===0){
      m.box(trim,0x51595d,[d*(width+.248),r-.06,z],[.328,.193,.446])
      m.box(chrome,0xb1aea1,[d*(width+.447),r-.166,z],[.144,.036,.523])
    }
  }
}
/** Low-floor 12-600: two independent cheek mouldings and an exposed,
 * unpainted drawhead. The nose tip and rail clearances retain their envelope. */
function oedoGear(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const z=-f.length/2,base=f.floor-.225,y=base-.066
  const lip:Finish=[.27,.14,.72,1]
  const lacquer:Finish=[.24,.12,.55,1]
  const casting:Finish=[.35,.46,.72,2]
  const machined:Finish=[.29,.43,.89,2]
  const grey=0xaaa99e,bright=0xe6e3d7
  const width=g.half-.026
  const metal=flatAt(z-.15)
  // The recessed transom is behind the painted pieces and does not bridge
  // their lower edges. Keep the central underside open to the track.
  m.box(trim,0x23272a,[0,base-.043,z+.458],[2.16,.184,.323])
  m.box(rubber,0x17181b,[0,base-.078,z+.302],[.84,.146,.183])
  for(const d of sides){
    // Cross sections along the curved front, folded over the top shelf and
    // closed on the inner edge. The inboard cut is visibly raked in front view.
    const row=(height:number,inboard:number,sweep:number,shrink:number):V[]=>[
      [d*inboard,height,z+sweep+.022],
      [d*(inboard+.019),height,z+sweep+.003],
      [d*.721,height,z+sweep+.025],
      [d*(.965-shrink*.5),height,z+sweep+.061],
      [d*(1.062-shrink),height,z+sweep+.106],
      [d*(1.152-shrink),height,z+sweep+.184],
      [d*(1.194-shrink),height,z+sweep+.289],
      [d*(width-shrink),height,z+sweep+.476]
    ]
    const shelf=row(base-.06,.512,.145,.012)
    const top=row(base-.059,.495,.038,0)
    const bevel=row(base-.08,.474,.018,0)
    const foot=row(.202,.401,.072,.043)
    const bottom=row(.177,.419,.086,.049)
    const bottomBack=row(.177,.448,.232,.06)
    m.loft(lip,0xe95591,shelf,top)
    m.loft(lip,0xf769a2,top,bevel)
    m.loft(lacquer,0xd13976,bevel,foot)
    m.loft(lacquer,0xa6255b,foot,bottom)
    m.loft(paint,0x67203f,bottom,bottomBack)
    m.loft(trim,0x372336,bottomBack,shelf)
    const edges=[shelf,top,bevel,foot,bottom,bottomBack]
    for(const index of [0,7]){
      const outer=edges.map(s=>s[index])
      for(let k=1;k<outer.length-1;k++)m.quad(lacquer,0x8a2147,outer[0],outer[k],outer[k+1],outer[k+1])
    }
    // Thin black expansion joint below the cab's body-colour chin.
    const gasket=row(base-.046,.463,.139,.011)
    m.loft(rubber,0x141517,gasket,gasket.map(([x,,depth])=>[x,base+.006,depth-.002]))
    m.rod(casting,0x938f82,[d*.168,y-.088,z+.086],[d*.428,y-.046,z+.226],.022,8)
    m.rod(trim,0x393b3a,[d*.363,y+.018,z+.223],[d*.403,y+.096,z+.296],.026,8)
  }
  // Rectangular cast shell, open mouth and a bright tapered locking horn.
  m.housing(casting,grey,[0,y,z+.085],[.348,.234,.459],.022)
  m.housing(machined,0xd5d2c6,[0,y+.107,z+.061],[.379,.041,.393],.015,'y')
  m.box(rubber,0x1b1e20,[0,y,z-.142],[.281,.174,.017])
  m.ring(machined,bright,metal,0,y,.349,.242,.024,.027,flatAt(z-.159),.017,6)
  m.ring(trim,0x535454,flatAt(z-.16),0,y,.291,.185,.014,.009)
  m.rod(casting,0xb6b3a6,[.041,y,z-.14],[.038,y,z-.196],.091,16,.081)
  m.rod(machined,bright,[.038,y,z-.196],[-.014,y-.011,z-.303],.081,18,.043)
  m.rod(casting,0xafa99d,[-.014,y-.011,z-.303],[-.014,y-.011,z-.31],.043,16,.037)
  m.rod(rubber,dark,[-.014,y-.011,z-.309],[-.014,y-.011,z-.31],.022,12)
  m.housing(trim,0x3a3a38,[0,y-.134,z+.027],[.291,.099,.33],.013)
  m.housing(casting,0xb2afa6,[0,y-.211,z+.013],[.478,.147,.327],.014)
  m.ring(machined,0xd9d6ce,flatAt(z-.154),0,y-.211,.471,.145,.009,.013)
  m.round(casting,0x9e9c94,flatAt(z-.152),0,y-.211,.44,.114,.007)
  if(!m.detailed)return
  for(const d of sides){
    m.rod(machined,0xd3cdc1,[d*.204,y-.139,z-.113],[d*.204,y-.102,z-.113],.021,8)
    m.rod(trim,0x454545,[d*.204,y-.101,z-.113],[d*.204,y-.093,z-.113],.011,6)
    m.box(casting,0xc4c2b8,[d*.123,y+.135,z+.059],[.024,.018,.38])
    for(const t of sides){
      m.rod(trim,0x64625b,[d*.147,y+t*.095,z-.156],[d*.147,y+t*.095,z-.166],.011,7)
      m.rod(trim,0x51514e,[d*.202,y-.211+t*.048,z-.147],[d*.202,y-.211+t*.048,z-.16],.008,6)
    }
  }
  m.rod(trim,0x323633,[.032,y+.069,z-.206],[.018,y+.051,z-.274],.011,7)
  m.rod(trim,0x323633,[-.038,y-.028,z-.23],[-.051,y-.015,z-.265],.013,7)
  for(let i=0;i<6;i++){
    const x=-.147+i*.06
    m.box(casting,0x8b8981,[x,y-.212,z-.154],[.041,.035,.005])
  }
}
// The skirt is part of the cab moulding. Its cutout follows the coupler
// rather than punching an identical opening through each generation.
function korailApron(m:CoachMesh,f:TrainSpec,front:number,y:number){
  const flat=f.number==='5111',round=f.number==='311047',old=flat||round
  const white=f.number==='312025'
  const rows=round?[[.933,.43],[.822,.446],[.654,.42],[.532,.321],[.465,.161],[.451,.004],[.336,.004]]:
    flat?[[.933,.39],[.797,.39],[.784,.766],[.537,.736],[.48,.633],[.471,.004],[.208,.004]]:
    white?[[.933,1.26],[.693,1.268],[.551,1.29],[.514,1.351]]:
    [[.933,1.256],[.713,1.256],[.517,1.31],[.449,1.369]]
  const mat=old?alloy:paint
  const surface=white?f.body:round?0xb9b9b4:flat?0xa9aba4:0x1756a1
  const fascia=old?.071:.159
  if(!old){
    m.housing(rubber,0x16191e,[0,.748,front+.286],[2.692,.562,.244],.084)
    m.housing(trim,0x494949,[0,.343,front+.375],[2.707,.337,.258],.028)
    m.box(trim,0x1c2025,[0,.19,front+.264],[2.646,.051,.098])
  }
  for(const d of sides){
    const row=([h,width]:number[]):V[]=>{
      if(round){
        const t=(.933-h)/.597
        // Fold the skirt back under the bulbous cab, lifting the outer
        // corners clear of the contrasting straight stainless running board.
        const curve=(x:number,z:number,lift:number):V=>[d*x,h+t**3*lift,front+z+.098*t**3]
        return [curve(width,.107,0),curve(.942,.146,0),curve(1.271,.219,.014),
          curve(1.459,.307,.066),curve(1.542,.411,.147),curve(1.56,.513,.193),curve(1.56,1.081,.193)]
      }
      const k=(.925-h)*.076
      return [[d*width,h,front+fascia+k],[d*1.374,h,front+.148+k],[d*1.488,h,front+.214+k],
        [d*1.541,h,front+.305+k],[d*1.56,h,front+.485],[d*1.56,h,front+1.081]]
    }
    for(let k=1;k<rows.length;k++){
      const p=row(rows[k-1]),q=row(rows[k])
      m.loft(mat,surface,p,q)
      if(rows[k][1]>.008&&rows[k-1][1]>.008)m.rod(trim,0x494846,p[0],q[0],.012,6)
    }
    const lower=row(rows.at(-1)!)
    for(let i=1;i<lower.length;i++)m.rod(trim,0x696961,lower[i-1],lower[i],.012,6)
    if(old){
      // Lifting sockets and recessed inspection covers below the lamps.
      const u=d*(round?.904:1.022)
      m.housing(trim,0x525453,[u,.788,front+.117],[.212,.239,.093],.063)
      m.rod(rubber,dark,[u,.805,front+.084],[u,.805,front+.058],.077,12)
      m.rod(alloy,0xadaba7,[u,.805,front+.07],[u,.805,front+.042],.041,10)
      if(flat)m.ring(trim,steel,flatAt(front+.131),d*.832,.398,.25,.279,.011,.006)
    }else{
      const u=d*.89
      m.housing(trim,0x2f3336,[u,.803,front+.115],[.391,.286,.253],.044)
      for(let k=0;k<5;k++)m.box(trim,0x757676,[u,.691+k*.055,front-.026],[.344,.022,.072])
      for(const s of sides)m.rod(alloy,0x959698,[u+s*.164,.686,front+.004],[u+s*.164,.686,front-.019],.019,7)
      m.box(trim,0x30363b,[d*.359,.75,front+.088],[.092,.445,.143])
      m.rod(trim,0x575c5d,[d*.42,.813,front-.044],[d*.463,.566,front+.019],.029,7)
      m.tube(rubber,0x222426,[[d*.326,.79,front+.07],[d*.362,.633,front-.039],[d*.438,.55,front-.076],
        [d*.682,.488,front-.099],[d*.857,.489,front-.031],[d*.954,.564,front+.027],[d*.978,.715,front+.06]],.024,9)
      m.box(trim,0x5a5e5d,[d*.402,.612,front-.049],[.145,.067,.093])
      const chain=(t:number):V=>[d*(.473+.609*t),.552-.174*t-.122*Math.sin(Math.PI*t),front-.04+.106*t]
      const links=m.detailed?16:3
      for(let j=0;j<links;j++)
        m.rod(alloy,j%2?0x756d56:0x979082,chain(j/links),chain((j+1)/links),j%2?.009:.015,5)
      for(const s of sides)m.box(trim,0x4d5353,[d*.789+s*.063,.397,front+.224],[.024,.297,.06])
    }
  }
  if(round||white){
    // A soft protective hood over the mechanical coupler. Unequal folds
    // keep the raised corners distinct from the flat front of the skirt.
    const ring=(z:number,w:number,h:number,shift:number):V[]=>{
      const profile=[[1,.42],[.74,.91],[.02,1],[-.83,.773],[-1,.13],[-.784,-.79],[-.42,-1],[.623,-.971],[.899,-.44]]
      return profile.map(([a,b],i)=>[w*a+shift,y+b*h-.068,front+z+.036*Math.sin(i*19+z*7)])
    }
    const a=ring(.112,.287,.215,0),b=ring(-.197,.263,.213,.021),c=ring(-.356,.181,.201,-.017)
    m.loft(rubber,0x202328,a,b,true);m.loft(rubber,0x292a2f,b,c,true)
    for(let i=0;i<c.length;i++){
      const j=(i+1)%c.length,q:V=[.012,y-.094,front-.336]
      m.quad(rubber,i%2?0x2f3134:0x222426,c[i],c[j],q,q)
    }
  }
  if(round)m.tube(rubber,dark,[[.536,.862,front+.022],[.575,.525,front-.041],[.69,.493,front-.063],[.969,.527,front-.031],[1.057,.571,front+.012],[1.109,.803,front+.04]],.022)
  if(flat){
    // Narrow stepped sill, opening for the automatic coupler and jumper
    // draped across the skirt on the early 5000-series face.
    for(const d of sides){
      m.box(alloy,0x878883,[d*.972,.943,front+.091],[1.155,.143,.087])
      m.box(chrome,0xb4b6b6,[d*.969,1.016,front+.074],[1.158,.019,.071])
      m.box(trim,0x494a45,[d*.377,.605,front+.085],[.449,.072,.108])
      m.box(alloy,0x89867d,[d*.524,.776,front+.083],[.113,.173,.054])
      m.rod(rubber,dark,[d*.524,.789,front+.067],[d*.524,.789,front+.033],.043,10)
    }
    m.rod(alloy,0x858375,[-.623,.831,front+.141],[-.562,.686,front-.088],.051,12)
    m.tube(rubber,0x202022,[[-.562,.686,front-.088],[-.489,.53,front-.124],[-.358,.406,front-.147],
      [-.244,.367,front-.151],[-.093,.346,front-.15],[.103,.367,front-.128]],.031,9)
    m.rod(alloy,0x8a8178,[.078,.367,front-.128],[.231,.403,front-.105],.043,10)
    m.rod(trim,0x535350,[.184,.403,front-.105],[.195,.56,front+.139],.011,6)
  }
}

function endGear(m:CoachMesh,f:TrainSpec,g:CarSpace){
  // These cab ends include their own exposed or recessed coupling equipment.
  if(/^K(?:[234679cdfgh]|eX?)$/.test(f.code))return
  if(f.code==='E'){oedoGear(m,f,g);return}
  const base=f.floor-.225,front=-f.length/2,y=base-.107
  m.box(trim,dark,[0,y+.013,front+(f.code==='K1'?.514:.321)],[f.code==='Ka'||f.code==='Kb'?.59:1.574,.26,.521])
  if(!'GME'.includes(f.code)&&f.code!=='Ka'&&f.code!=='Kb')m.box(rubber,0x090e13,[0,y-.186,front+.528],[1.841,.59,.128])
  m.box(trim,frame,[0,y,front+.066],[.417,.302,.241])
  m.box(trim,0x777d7c,[0,y,front-.025],[.332,.265,.231])
  const near=front-.15
  if(m.detailed&&f.code!=='K1'&&f.code!=='K5')couplerDetail(m,f,0,y,near)
  m.ring(alloy,0x9f9e96,flatAt(near),0,y,.334,.255,.029,.037)
  m.round(rubber,0x161719,flatAt(near+.005),0,y,.279,.196,.019)
  m.rod(trim,0x888780,[-.062,y,near],[.018,y,near-.149],.077,8,.041)
  m.box(chrome,steel,[.086,y-.033,near-.028],[.085,.086,.089])
  m.box(trim,0x6a7175,[0,y-.196,front-.037],[.331,.099,.157])
  if(f.code==='K5')return woojinGear(m,f,front,y)
  if(f.code==='K1')return korailApron(m,f,front,y)
  if(f.code==='K8'||f.code==='Ka'||f.code==='Kb')return
  const width=g.half-.044
  for(const d of sides){
    for(const k of sides)m.rod(trim,dark,[.13*d,y+k*.087,near],[.13*d,y+k*.087,near-.013],.018,6)
    m.box(trim,steel,[d*.455,y+.036,front+.23],[.14,.188,.12])
    m.tube(trim,0x555e5e,[[d*.423,y+.112,front+.232],[d*.435,y-.133,front+.198],[d*.404,y-.166,front+.187],[d*.344,y-.17,front+.184]],.021,7)
    m.box(enamel,0x848b87,[d*.791,y-.023,front+.209],[.219,.197,.164])
    if(f.code==='G'||f.code==='M'){
      m.box(trim,frame,[d*(width-.168),base-.147,front+.397],[.241,.226,.212])
      m.box(enamel,0x737c81,[d*(width-.168),base-.185,front+.304],[.186,.13,.064])
      if(f.code==='M'){
        m.box(paint,f.body,[d*.788,base-.047,front+.237],[.896,.096,.167])
        m.box(trim,0x1b2221,[d*.781,base+.028,front+.127],[.931,.019,.016])
      }
      continue
    }
    if(f.code==='Kl'||f.code==='Km')continue
    // Plow/skirt is open at the coupler and follows the front corner taper.
    const bottom=f.code==='E'?.206:.185
    const top=base-.051
    const shape:V[]=[
      [d*.575,top,front+.184],[d*(width-.125),top,front+.272],[d*width,top,front+.451],[d*(width-.011),top,front+.988]
    ]
    const end:V[]=[
      [d*.407,bottom+.145,front+.281],[d*(width-.219),bottom+.139,front+.352],
      [d*(width-.051),bottom+.157,front+.55],[d*(width-.028),bottom+.194,front+.988]
    ]
    const lower:V[]=end.map(([x,_,z])=>[x,bottom,z+.01])
    const color=f.code==='E'?f.band:f.code==='C'?0x797e81:0xb0b9bd
    m.loft(f.code==='E'?paint:alloy,color,shape,end)
    m.loft(f.code==='E'?paint:alloy,tint(color,.904),end,lower)
    m.loft(trim,0x373f42,lower,lower.map(([x,y,z])=>[x,y-.029,z+.005]))
    m.quad(alloy,color,end[0],[0,bottom+.145,front+.281],[0,bottom,front+.291],lower[0])
    m.box(trim,0x41494e,[d*.689,top-.141,front+.229],[.014,.226,.013])
    if(m.detailed) {
      // Access covers on the sheet-metal skirt follow the taper of each side.
      const cover=(u:number,v:number):V=>[
        d*(.871+u+.136*v),bottom+.331+v,front+.260+u*.118-v*.245
      ]
      m.ring(trim,0x484f54,cover,0,0,.188,.195,.008,.006)
      for(const a of sides)for(const b of sides){
        const p=cover(.073*a,.077*b)
        m.rod(trim,0x3c4345,p,[p[0],p[1],p[2]-.009],.0065,7)
      }
      m.ring(trim,0x3b4447,sideAt(d*(width-.03)),front+.747,top-.208,.211,.229,.014,.011)
    }
  }
}
function connector(m:CoachMesh,f:TrainSpec,z:number,sign:number){
  const b=f.floor,y=b+.96
  const open=f.code==='Ke'||f.code==='K1'&&f.number.startsWith('312')
  const fold=(mat:Finish,col:number,at:number,width:number,height:number,depth:number)=>{
    if(!open)return m.box(mat,col,[0,y,at],[width,height,depth])
    const jamb=(width-1)/2,head=y+height/2,foot=y-height/2
    for(const d of sides)m.box(mat,col,[d*(.5+jamb/2),y,at],[jamb,height,depth])
    m.box(mat,col,[0,(head+b+1.97)/2,at],[1,head-b-1.97,depth])
    m.box(mat,col,[0,(foot+b+.02)/2,at],[1,b+.02-foot,depth])
  }
  fold(rubber,0x202528,z+sign*.139,1.303,2.04,.284)
  for(let i=0;i<4;i++)fold(trim,0x353b3e,z+sign*(.033+i*.049),1.321,2.087,.023)
  m.box(trim,frame,[0,b-.211,z+sign*.18],[.333,.242,.4])
  for(const d of sides)m.box(rubber,0x1b2225,[d*(f.width/2-.067),b+.733,z+sign*.093],[.069,1.841,.23])
}
export function equipment(m:CoachMesh,f:TrainSpec,g:CarSpace,cab:boolean){
  const b=f.floor,L=f.length
  m.box(trim,frame,[0,b-.198,(g.front+g.back)/2],[f.width-.106,.182,g.back-g.front])
  if(f.code==='Kj'||f.code==='Kn'){
    rubberEquipment(m,f)
    connector(m,f,g.back,1)
    if(!cab)connector(m,f,g.front,-1)
    return
  }
  if(f.code==='Kk'){
    // A single ART car has an outward-facing end on both sides, no gangway.
    for(const d of sides){
      const z=d*(L/2-2.75)
      bogie(m,f,z)
      m.box(trim,0x373d41,[0,.191,z],[.692,.342,1.634])
      m.box(alloy,0x686963,[0,.003,z],[.591,.038,1.518])
      m.box(paint,0x184ca4,[d*(g.half-.067),.682,0],[.127,.139,L-.796])
      m.housing(alloy,0xc9cdcd,[0,f.height+.063,d*4.12],[1.85,.21,3.844],.103)
      m.box(trim,0x626767,[d*.979,f.height+.03,d*4.12],[.124,.098,3.205])
    }
    m.box(trim,steel,[0,.523,0],[2.691,.305,L-8.807])
    return
  }
  if(m.distant){
    m.box(trim,0x40474b,[0,b-.411,0],[f.width-.419,.372,L-7.5])
    const radius=f.code==='E'?.305:.398
    for(const d of sides){
      const center=d*(L/2-2.87)
      m.box(trim,0x383c40,[0,b-.386,center],[1.83,.277,2.847])
      for(const v of sides)for(const s of sides){
        const x=s*(f.gauge/2+.023),z=center+v*.998
        m.rod(trim,0x272a2b,[x-.078,radius,z],[x+.078,radius,z],radius,8)
      }
    }
    if(f.code==='Ke')connector(m,f,g.back,1)
    else m.box(rubber,dark,[0,b+.876,g.back+.18],[1.408,2.196,.44])
    if(cab)endGear(m,f,g)
    if(f.wire&&f.code!=='E')m.box(trim,steel,[0,f.height+.111,0],[1.492,.337,5.432])
    return
  }
  for(const d of sides) {
    bogie(m,f,(L/2-(L<18?2.627:3.036))*d)
    m.box(trim,dark,[(g.half-.16)*d,b-.221,0],[.19,.143,L-(f.number==='311047'?1.04:.671)])
  }
  const packs=L<18?4:5
  for(let j=0;j<packs;j++){
    const z=(j-(packs-1)/2)*1.62
    for(const d of sides) {
      const x=d*(g.half-.463),hh=f.code==='E'?.263:.409
      const color=[0x74797c,0x454c52,0x989b98,0x666e71][(j+(d>0?0:2))%4]
      m.box(enamel,color,[x,b-.255-hh/2,z],[.668,hh,1.495])
      const outside=d*(g.half-.119)
      m.box(trim,tint(color,.826),[outside,b-.244-hh/2,z],[.032,hh*.809,1.392])
      if(!m.detailed)continue
      if(j%2===0) {
        for(let k=0;k<17;k++)m.box(trim,0x22292e,[outside+d*.023,b-.251-hh/2,z-.429+k*.055],[.023,hh*.56,.021])
      }else {
        m.box(trim,0x282e30,[outside+d*.024,b-.223-hh/2,z+.281],[.019,.042,.165])
        for(const e of sides)m.box(alloy,0xa1a9a9,[outside+d*.019,b-.205-hh/2,z+e*.571],[.029,.082,.074])
      }
    }
  }
  connector(m,f,g.back,1)
  if(cab)endGear(m,f,g)
  else connector(m,f,g.front,-1)
  if(f.wire) {
    if(f.code==='K1'){
      const legacy=f.number==='5111'||f.number==='311047'
      const first=legacy?-6.83:-7.78
      for(const z of (cab?[first,-1.01,5.96]:[-4.67,4.67])){
        const height=legacy?.382:.515
        const unit=legacy?0x9e9d99:0xc9cace
        m.housing(alloy,unit,[0,f.height+height/2-.074,z],[1.638,height,2.747],.176)
        if(!legacy)m.housing(alloy,0x979b9f,[0,f.height+height/2-.071,z-.823],[1.65,height+.006,.257],.17)
        if(z===first){
          m.rod(trim,0xa99d85,[0,f.height-.065,z-1.591],[0,f.height+.102,z-1.591],.085,16)
          m.rod(alloy,0x9c9994,[0,f.height+.102,z-1.591],[0,f.height+.124,z-1.591],.067,10)
        }
        for(const d of sides){
          m.box(trim,0x45484a,[d*.823,f.height+.142,z],[.014,.196,1.769])
          for(let j=0;j<=5;j++)m.box(alloy,unit,[d*.842,f.height+.142,z-.88+.352*j],[.018,.202,.023])
          for(let j=0;j<6;j++)m.box(alloy,steel,[d*.835,f.height+.059+j*.034,z],[.021,.012,1.768])
        }
      }
      return
    }
    if(f.code==='K5'){
      for(const s of sides){
        const z=3.27*s
        m.housing(alloy,0xd8d9d5,[0,f.height+.087,z],[1.77,.291,3.257],.107,'x')
        for(const d of sides){
          const x=.89*d
          m.box(trim,0x373e43,[x,f.height+.111,z],[.018,.13,1.719])
          for(let k=0;k<5;k++)m.box(alloy,0xb1b4b3,[x*1.012,f.height+.056+k*.028,z],[.018,.012,1.73])
        }
        if(cab)m.rod(alloy,0xb8b9b6,[s*.68,f.height-.04,g.front+.424],[s*.68,f.height+.107,g.front+.424],.043,10)
      }
      return
    }
    const low=f.code==='E',y=f.height
    for(const d of sides){
      const z=d*2.412
      const h=low?.091:.324
      m.box(trim,0x828687,[0,y+h/2-.031,z],[1.561,h,3.261])
      for(const s of sides)m.box(trim,frame,[s*.781,y+h/2-.027,z],[.021,h*.611,2.813])
      for(let j=0;j<2;j++){
        const a=z+(j-.5)*1.36
        m.rod(rubber,dark,[0,y+h-.022,a],[0,y+h-.006,a],.55,15)
        if(m.detailed)for(let k=-6;k<=6;k++)m.box(trim,0x858a8b,[k*.083,y+h+.002,a],[.026,.016,1.07])
      }
    }
    if(cab){
      m.rod(alloy,0x909493,[0,y-.036,g.front+.735],[0,y+.16,g.front+.735],.05,9)
      m.box(trim,0x737b7c,[0,y+.173,g.front+.735],[.099,.06,.198])
    }
  }
}
/** Single-arm current collector. Supply shoe lines use bogie-mounted gear instead. */
export function pantograph(m:CoachMesh,f:TrainSpec) {
  const y=f.height,z=-(f.length/2-2.63),top=f.wire
  for(const d of sides) {
    for(const a of sides)m.rod(enamel,0xe3ddd1,[d*.407,y-.032,z+a*.651],[d*.407,y+.145,z+a*.651],.064,7)
    m.box(trim,steel,[d*.407,y+.163,z],[.066,.07,1.669])
    m.rod(trim,frame,[d*.22,y+.195,z+.479],[d*.22,y+(top-y)*.504,z-.855],.031,7)
    m.rod(trim,steel,[d*.22,y+(top-y)*.504,z-.855],[d*.263,top-.139,z+.187],.022,7)
    m.box(trim,0x484342,[0,top-.023,z+.185+d*.14],[1.511,.046,.066])
    for(const k of sides)m.rod(trim,frame,[k*.75,top-.025,z+.185+d*.14],[k*.925,top-.128,z+.185+d*.14],.019,6)
  }
  m.box(alloy,steel,[0,top-.089,z+.173],[.756,.069,.361])
  m.rod(trim,frame,[-.431,y+.201,z+.48],[.431,y+.201,z+.48],.048,8)
}
