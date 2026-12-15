import {Vector3} from 'three'
import type {IntercityCar,Railcar} from './intercity.ts'
import {alloy,flatAt,led,light,mix,monitor,paint,rubber,sideAt,sides,trim,window,type Surface,type V} from './geometry.ts'

// Representative consists and roof equipment. Korail specifies a 143 m
// six-car ITX. The split among individual cars is an estimate.
// https://info.korail.com/info/contents.do?key=1507
// https://railway.or.kr/Papers_Conference/201702/pdf/KSR2017S245.pdf
// Passing views at 08:36 and 09:12 https://www.youtube.com/watch?v=0OUkAdWoBJQ
// https://ameblo.jp/usagidaira88/entry-12847538589.html
// https://yamacyan77.seesaa.net/article/200806article_7.html
// https://kotsushokai.livedoor.blog/archives/18055989.html
const ivory=0xe4e2da,blue=0x195ca7,scarlet=0xd6253a,steel=0xa6a8ac,coal=0x272b34,glass=0x213744
const itxRed=0xc8203a

function chassis(m:Railcar,spacing:number){
  for(const s of sides){
    m.bogie(s*spacing)
    m.box(alloy,0x484a4e,[0,.64,s*2.72],[2.38,.61,4.58])
  }
  m.box(rubber,coal,[0,.65,0],[1.8,.52,.79])
}

// The wordmark is made from short strokes so coaches share the same
// material and never allocate a separate text atlas.
function korail(m:Railcar,S:Surface,w:number){
  const mark=[
    [0,0,0,1],[0,.45,.73,1],[.18,.61,.74,0],
    [1.97,0,1.97,1],[1.97,1,2.58,1],[2.58,1,2.58,.53],[2.58,.53,1.97,.53],[2.24,.53,2.67,0],
    [2.86,0,3.25,1],[3.25,1,3.63,0],[3.03,.34,3.48,.34],
    [3.87,0,3.87,1],[4.22,1,4.22,0],[4.22,0,4.87,0]
  ]
  const at:Surface=(x,y)=>S((x-2.43+y*.09)*w/5,(y-.5)*w/5)
  for(const [a,b,c,d] of mark){
    const k=.09/Math.hypot(c-a,d-b),x=(b-d)*k,y=(c-a)*k
    m.quad(paint,blue,at(a+x,b+y),at(c+x,d+y),at(c-x,d-y),at(a-x,b-y))
  }
  m.ring(paint,blue,at,1.33,.5,1.02,1.12,.49,.18,at,.3,2)
  m.quad(paint,blue,at(.79,.86),at(1.31,.69),at(1.87,.12),at(1.43,.37))
}

// No. 8224 hauling a Mugunghwa. The recessed lamps sit above a solid
// blue buffer beam with two hose loops and a central coupler.
// https://yamacyan77.up.seesaa.net/00402266N000000002/8222_mug_1213.jpg
function locomotive(m:Railcar){
  chassis(m,5.18)
  m.box(paint,blue,[0,1.04,0],[2.98,.54,18.61])
  m.box(paint,ivory,[0,1.86,0],[3,1.11,18.62])
  m.box(paint,ivory,[0,2.84,0],[3,.86,16.86])
  m.box(alloy,0x666771,[0,3.56,0],[2.53,.58,16.93])
  for(const s of sides){
    const side=sideAt(s*1.514)
    // Blue sloping eaves and ventilation grilles above the white flank.
    m.quad(paint,blue,[1.5*s,3.26,-7.77],[1.5*s,3.26,7.77],[1.23*s,3.85,7.49],[1.23*s,3.85,-7.49])
    korail(m,(x,y)=>side(-s*x,y+2.35),3.12)
    for(const end of sides){
      m.sheet(paint,0x97999b,side,end*5.94,1.22,end*6.8,3.22)
      m.sheet(paint,ivory,sideAt(s*1.524),end*5.98,1.26,end*6.76,3.21)
      const door=sideAt(s*1.535)
      m.round(window,glass,door,end*6.37,2.9,.33,.51,.054,2)
      m.sheet(alloy,coal,door,end*6.07,2.05,end*6.12,2.24)
      for(const z of [5.9,6.84])m.sheet(trim,steel,door,end*z,1,end*(z+.033),2.51)
      m.sheet(trim,coal,side,end*5.94,.83,end*6.83,1.24)
      for(const y of [.88,1.04,1.20])m.sheet(alloy,steel,door,end*6.01,y,end*6.77,y+.034)
      for(let j=0;j<5;j++){
        const z=end*(4.56+j*.18)
        m.quad(rubber,coal,[1.49*s,3.32,z],[1.49*s,3.32,z+.13],[1.29*s,3.74,z+.13],[1.29*s,3.74,z])
      }
    }
    const face=(offset:number):Surface=>(x,y)=>[x,y,s*(9.32-(y-2.41)*.61+offset)]
    m.sheet(paint,0xe44148,face(0),-1.5,2.41,1.5,3.82)
    m.sheet(rubber,coal,face(.014),-1.29,2.79,1.29,3.82)
    m.sheet(alloy,0x6a7076,face(.029),-1.285,3.62,1.285,3.82)
    m.box(paint,blue,[0,.65,s*8.65],[2.97,.31,1.31])
    m.box(rubber,coal,[0,.46,s*9.13],[2.61,.19,.55])
    for(const h of sides){
      m.quad(paint,0xe44148,[h*1.51,2.41,s*7.62],[h*1.51,2.41,s*9.32],
        [h*1.5,3.82,s*8.46],[h*1.25,3.82,s*7.43])
      m.sheet(paint,ivory,sideAt(h*1.514),s*7.35,2.41,s*7.87,3.26)
      m.sheet(window,0x385160,face(.028),h*.02,2.84,h*1.23,3.63)
      m.rod(rubber,coal,face(.046)(h*.52,2.75),face(.046)(h*.79,3.48),.019,4)
      const front=flatAt(s*9.328)
      m.sheet(paint,0x992534,front,h*.68,1.39,h*1.28,1.72)
      m.sheet(rubber,0x462635,flatAt(s*9.34),h*.72,1.43,h*1.24,1.67)
      for(const x of [.84,1.11]){
        m.round(alloy,steel,flatAt(s*9.35),h*x,1.55,.19,.19,.094,2)
        m.round(s<0&&x===.84?light:rubber,s<0&&x===.84?0xfff2cf:0x532c36,flatAt(s*9.36),h*x,1.55,.14,.14,.069,2)
      }
      m.box(rubber,coal,[h*.92,1.02,s*9.37],[.51,.33,.29])
      m.tube(rubber,0x191c20,[[h*1.09,1,s*9.52],[h*1.17,.47,s*9.61],
        [h*.96,.31,s*9.63],[h*.65,.48,s*9.62],[h*.52,1.04,s*9.54]],.048,5)
      m.box(alloy,steel,[h*.52,1.06,s*9.47],[.105,.09,.23])
      m.sheet(rubber,coal,face(.026),h*.39,2.48,h*.49,2.57)
    }
    m.sheet(paint,0x8b2935,face(.019),-.165,2.42,.165,2.72)
    m.round(s<0?led:rubber,s<0?0xfff1d1:coal,face(.035),0,2.56,.19,.19,.09,2)
    korail(m,(x,y)=>[s*x,2.07+y,s*9.34],1.56)
    // Fleet number 8224, with twin lower lamp clusters.
    const digit=(x:number,y:number)=>[x,y,s*9.35] as V
    for(const [i,bars] of ['abcdefg','abged','abged','fgbc'].entries()){
      for(const [j,[x,y,w,h]] of [[0,.16,.09,.02],[.07,.09,.02,.08],[.07,0,.02,.08],[0,0,.09,.02],[0,0,.02,.08],[0,.09,.02,.08],[0,.08,.09,.02]].entries()){
        if(!bars.includes('abcdefg'[j]))continue
        const a=s*(i*.127-.24+x)
        m.sheet(paint,coal,digit,a,1.56+y,a+s*w,1.56+y+h)
      }
    }
    m.box(rubber,coal,[0,.85,s*9.49],[.59,.44,.52])
    m.box(alloy,0x414448,[0,.85,s*9.75],[.41,.33,.066])
    m.box(rubber,coal,[s*.075,.85,s*9.784],[.16,.215,.009])
    m.box(alloy,0x4b5359,[0,.33,s*9.18],[2.81,.32,.51])
    m.box(alloy,0x50535b,[0,3.94,s*2.28],[1.31,.22,3.13])
    for(let j=0;j<4;j++)m.box(rubber,coal,[s*.79,4.06,-2.72+1.76*j],[.17,.39,.17])
    m.box(alloy,steel,[s*.79,4.26,0],[.04,.04,5.65])
  }
  m.pantograph(5.56,-1,3.87)
  m.box(alloy,coal,[0,4.01,-5.92],[1.34,.24,2.74])
}

function saloon(m:Railcar,itx:boolean,cab=false,last=false){
  const end=cab?12.25:11.75,start=cab?-8.65:-end+.26,z1=end-.26
  const half=itx?1.56:1.55
  chassis(m,cab?8.45:8.18)
  m.body(start,z1,2*half,3.7,itx?itxRed:ivory)
  if(!last)m.box(rubber,coal,[0,2.06,end-.14],[1.85,2.56,.28])
  if(!cab)m.box(rubber,coal,[0,2.06,-end+.14],[1.85,2.56,.28])
  for(const s of sides){
    const at=(extra:number)=>sideAt(s*(half+extra*.49))
    const side=at(.02)
    m.sheet(paint,itx?coal:scarlet,at(.01),start,itx?.96:1.89,z1,itx?3.13:3.04)
    if(itx){
      const z0=cab?-5.43:start
      m.sheet(alloy,steel,side,z0,.98,z1,1.91)
      m.sheet(paint,ivory,at(.033),z0,1.79,z1,1.92)
      for(let j=0;j<5;j++)m.sheet(alloy,0x757d86,at(.033),z0,1.03+j*.145,z1,1.072+j*.145)
      if(cab){
        const logo:Surface=(x,y)=>at(.05)(-7.14-s*(x+.14*y),1.47+y)
        m.sheet(alloy,steel,logo,-.397,-.104,-.34,.079)
        m.sheet(paint,scarlet,logo,-.389,.106,.21,.143)
        m.sheet(alloy,steel,logo,-.26,.019,-.087,.066)
        m.sheet(alloy,steel,logo,-.2,-.104,-.14,.065)
        for(const d of sides)m.quad(alloy,steel,logo(.05-d*.086,-.104),logo(.11-d*.086,-.104),logo(.11+d*.086,.068),logo(.05+d*.086,.068))
        m.quad(paint,ivory,side(z0,1.92),side(z0-1.39,.98),side(z0,.98),side(z0+.28,1.92))
        m.quad(paint,itxRed,side(start,1.85),side(start,3.22),side(-7.18,3.22),side(-8.54,1.85))
      }
    }else{
      m.sheet(paint,blue,side,start,3.04,z1,3.24)
      korail(m,(x,y)=>at(.031)(s*(7.55-x),1.46+y),1.59)
    }
    const n=cab?8:itx?10:12
    const left=cab?-6.36:-8.71,right=8.71
    for(let j=0;j<n;j++){
      const z=mix(left,right,j/(n-1)),w=itx?1.59:1.29
      m.round(rubber,0x121921,at(.034),z,2.47,w,.944,.1,1)
      m.sheet(window,glass,at(.045),z-w/2+.056,2.057,z+w/2-.056,2.886)
      m.sheet(monitor,0xf9e6be,at(.054),z-w/2+.09,2.776,z+w/2-.09,2.842)
      m.sheet(monitor,j%4===1?0x454d52:0x5c615e,at(.054),z-w/2+.08,2.22,z+w/2-.08,2.743)
      for(const x of sides)m.sheet(rubber,0x263440,at(.066),z+x*w*.27-.135,2.105,z+x*w*.27+.135,2.32)
    }
    for(const endSign of sides){
      const z=endSign<0&&cab?-8.05:endSign*(end-.99)
      m.sheet(rubber,coal,at(.056),z-.5,1,z+.5,3.11)
      m.sheet(paint,itx?0x373f49:blue,at(.065),z-.45,1.06,z+.45,3.09)
      m.round(window,0x17232a,at(.073),z,2.445,.49,.77,.1,1)
      m.sheet(alloy,steel,at(.075),z-.41,1.13,z+.41,1.19)
    }
    m.box(alloy,steel,[0,3.79,s*5.04],[1.68,.27,3.71])
    m.box(alloy,0x797e83,[0,3.938,s*5.04],[1.32,.036,2.79])
  }
}

function coach(m:Railcar){saloon(m,false)}
function tail(m:Railcar){
  saloon(m,false,false,true)
  m.round(rubber,coal,flatAt(11.51),0,2.28,1.15,2.15,.18,2)
  m.round(alloy,steel,flatAt(11.53),0,2.28,1.04,2.03,.15,2)
  m.round(rubber,coal,flatAt(11.55),0,2.59,.54,.84,.11,2)
  m.round(window,glass,flatAt(11.57),0,2.59,.48,.78,.09,2)
  m.box(alloy,coal,[0,.92,11.58],[.56,.32,.32])
  for(const s of sides){
    m.round(rubber,coal,flatAt(11.51),s*1.18,1.53,.195,.195,.097,2)
    m.round(monitor,0xff1723,flatAt(11.53),s*1.18,1.53,.153,.153,.076,2)
    m.box(alloy,coal,[s*.88,.89,11.47],[.48,.26,.27])
    m.tube(rubber,0x161a21,[[s*.94,.91,11.58],[s*.84,.51,11.66],[s*.61,.42,11.68],[s*.37,.84,11.6]],.044,5)
  }
}

// Iksan rear cab. Split coupler fairing, twin louvred vents, two
// recessed cylinders per lens and the single wiper parked diagonally.
// https://dynamic-media-cdn.tripadvisor.com/media/photo-o/08/d5/73/29/itx.jpg
// https://info.korail.com/crosseditor_u/binary/images/000001/ITX_SM.jpg
function itxCab(m:Railcar){
  saloon(m,true,true)
  const section=(a:number,y:number,offset=0):V=>{
    const width=1.56-.29*Math.max(0,1.37-y)-1.46*Math.pow(Math.max(0,y-3.18),2)
    const tip=-12.15+.26*Math.max(0,1.23-y)+.55*Math.max(0,y-1.26)+.47*Math.max(0,y-1.89)
    return [(width+offset)*Math.sin(a),y,-8.61+(tip+8.61-offset)*Math.cos(a)]
  }

  const levels=[.59,.86,1.26,1.62,1.89,2.39,2.93,3.18,3.36,3.52,3.64,3.69]
  const band=(y:number)=>{
    const limit=Math.min(1.57,.73+Math.max(0,y-1.62)*.53)
    const a=Array.from({length:15},(_,j)=>section((j-7)*limit/7,y))
    for(const k of [1,2]){
      const t=mix(limit,Math.PI/2,k/2)
      a.unshift(section(-t,y));a.push(section(t,y))
    }
    return a
  }
  const rows=levels.map(band)
  // Keep the highlights continuous across the painted fairing and
  // around the sweep back from the windscreen to each side window.
  const tangent=(a:V,b:V)=>new Vector3(...b).sub(new Vector3(...a)).normalize()
  const normals=rows.map((row,i)=>row.map((p,j):V=>{
    const across=tangent(row[j-1]??p,row[j+1]??p)
    const up=tangent(rows[i-1]?.[j]??p,rows[i+1]?.[j]??p)
    return across.cross(up).normalize().toArray()
  }))
  for(let i=1;i<rows.length;i++){
    const a=rows[i-1],b=rows[i],lo=normals[i-1],hi=normals[i]
    for(let j=0;j<18;j++){
      const red=i<=3||j<2||j>=16
      m.quad(paint,red?itxRed:0x454958,a[j],a[j+1],b[j+1],b[j],undefined,[lo[j],lo[j+1],hi[j+1],hi[j]])
    }
  }
  for(const y of [.59,3.69]){
    const a=band(y),centre:V=[0,y,-8.61]
    for(let i=0;i<18;i++)m.quad(paint,y<1?coal:0x484f56,a[i],a[i+1],centre,centre)
  }
  const windshield=(pad:number):Surface=>(u,v)=>{
    const a=(u-.5)*(1.47-.12*v+pad*.04)
    return section(a,2.27+v*1.06+pad*(v-.5)*.12,.026-pad*.014)
  }
  m.patch(rubber,0x161a21,windshield(1),10,4)
  m.patch(window,0x385061,windshield(0),10,4)
  const cover:Surface=(a,y)=>section(a,y,.031)
  for(const [a,b] of [[.59,.86],[.86,1.26],[1.26,1.62],[1.62,1.89],[1.89,2.17]])
    m.sheet(rubber,coal,cover,-.006,a,.006,b)
  m.patch(rubber,coal,(u,v)=>cover((u-.5)*1.06,2.17+.013*v),10,1)
  m.sheet(alloy,steel,cover,-.125,1.13,-.02,1.23)
  m.tube(rubber,coal,[0,.25,.5,.75,1].map(t=>section(.54*t,2.23+.56*t,.064)),.025,4)
  m.tube(rubber,coal,[0,.5,1].map(t=>section(.51+.05*t,2.46+.71*t,.072)),.016,4)
  for(const s of sides){
    const lens=(size:number,offset:number):Surface=>(u,v)=>{
      const a=.925+(u-.5)*size
      return section(s*a,2.12+(a-.925)*.79+(v-.5)*size*.74*Math.sin(u*Math.PI),offset)
    }
    m.patch(rubber,0x171c27,lens(.96,.04),9,3)
    for(const a of [.78,1.05]){
      const pane=(offset:number):Surface=>(x,y)=>section(s*(a+.33*x),2.12+(a-.925)*.79+y,offset)
      m.round(alloy,0x747981,pane(.067),0,0,.228,.228,.113,2)
      m.round(a>1?led:light,0xf7ffe8,pane(.081),0,0,.171,.171,.085,2)
    }
    m.round(rubber,0x7c1830,cover,s*.195,.9,.176,.266,.088,2)
    for(let j=-3;j<=3;j++){
      const h=.9+j*.031,w=.079*Math.sqrt(1-j*j/16)
      m.sheet(rubber,0x22181c,(x,y)=>section(x,y,.044),s*.195-w,h,s*.195+w,h+.013)
    }
    m.ring(rubber,coal,cover,s*.38,1.86,.139,.08,.018,.011,cover,.007,1)
  }
}
function itxCoach(m:Railcar){saloon(m,true)}
function itxPower(m:Railcar){itxCoach(m);m.pantograph(-9.12)}

export const classicCars:Record<'mugunghwa'|'itx',IntercityCar[]>={
  mugunghwa:[
    {length:19.58,build:locomotive},
    ...Array.from({length:5},()=>({length:23.5,build:coach})),
    {length:23.5,build:tail}
  ],
  itx:[
    {length:24.5,build:itxCab},
    {length:23.5,build:itxPower},
    {length:23.5,build:itxCoach},
    {length:23.5,build:itxCoach,reverse:true},
    {length:23.5,build:itxPower,reverse:true},
    {length:24.5,build:itxCab,reverse:true}
  ]
}
