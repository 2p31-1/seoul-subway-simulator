import {alloy,clamp,led,light,mix,monitor,paint,rail,rubber,sideAt,sides,window,
  type Surface,type V} from './geometry.ts'
import type {IntercityCar,Railcar} from './intercity.ts'

// Overall dimensions incl. couplers and the 3.15 m body width:
// https://info.korail.com/info/contents.do?key=1505
// https://info.korail.com/info/contents.do?key=2731
// The intermediate car pitch absorbs the coupling gaps. Sections and
// window spacing are visual estimates for the original silver liveries.
const cabLength=26.25,half=1.575
const skin=half-.022
const mask=0x172330,glazing=0x284156,seal=0x252a31,gold=0xe7bf79

// Offset from the tip, half width, roof above rail and lower skirt.
type Section=[number,number,number,number]
const eum:Section[]=[
  [0,.47,1.11,.54],[.09,.74,1.22,.49],[.27,.96,1.36,.43],[.62,1.10,1.56,.40],
  [1.12,1.18,1.72,.38],[1.85,1.30,2.01,.38],[2.75,1.42,2.56,.42],
  [3.65,1.51,3.14,.60],[4.6,1.56,3.61,.86],[5.55,half,3.94,.96],
  [6.55,half,4.07,.96],[7.7,half,4.08,.96]
]
const cheong:Section[]=[
  [0,.42,1.03,.50],[.12,.70,1.17,.46],[.30,.91,1.29,.42],[.77,1.07,1.54,.38],
  [1.31,1.17,1.69,.37],[2.15,1.27,1.88,.37],[3.12,1.40,2.34,.40],
  [4.16,1.51,2.97,.54],[5.22,1.56,3.56,.79],[6.22,half,3.91,.96],
  [7.24,half,4.06,.96],[8.2,half,4.08,.96]
]

// Eum's fine gold piping follows the upper edge of the windows. The
// original Cheongryong sets have a wider wave under the window band.
// https://www.chosun.com/national/weekend/2021/01/16/WYLCBWHZTZGXBIJSPHL6KERBBI/
// https://www.hyundaimotorgroup.com/ko/news/CONT0000000000145297
// Front and three-quarter photographs. Both noses have a recessed
// opening beside the centre seam, below the swept lamp clusters.
// https://www.mt.co.kr/estate/2022/10/17/2022101708221277428
// https://www.hochgeschwindigkeitszuege.com/suedkorea/ktx-eum.php
// https://www.chosun.com/national/transport-environment/2024/04/22/ZEYYPOXP5VG3JLO3R7CXD6ME6M/
// https://www.fnnews.com/news/202405011449528425
function shell(m:Railcar,length:number,cab:boolean,dragon:boolean){
  const profile=dragon?cheong:eum
  const silver=dragon?0xb4ccdf:0x97b1d6
  const start=-length/2,shift=dragon?.5:0
  const sections:Section[]=cab?
    [...profile,[8.55+shift,half,4.08,.96],[9.7+shift,half,4.08,.96],[10.4+shift,half,4.08,.96]]:
    [[.15,half,4.08,.96]]
  sections.push([length-.15,half,4.08,.96])
  const colors=[0x455360,0x72869c,silver,dragon?gold:silver,mask,dragon?mask:gold,
    silver,silver,silver,silver]
  const outline=([d,w,h,b]:Section,side:number):V[]=>{
    const z=start+d,span=h-b
    const edge=dragon?.59:.66
    const top=h-Math.min(edge,span*.23)
    const step=cab?clamp((d-7.7-shift)/2.7):1
    const band=Math.min(top-.14,1.84+.63*(1-step))
    const taper=cab?clamp(1-d/1.35):0
    const at=(f:number,y:number):V=>[side*Math.min(skin,w)*f,y,z+taper*(.035*f*f+.05*Math.max(0,.67-y))]
    return [at(0,b),at(.86,b+span*.036*taper),at(1,b+span*(.10+.13*taper)),
      at(1,band-(dragon?.17:.044)*(cab?clamp((d-3)/2,.07):1)),at(1,band),
      at(1,top-.047),at(1,top),at(.96,h-(h-top)*.50),
      at(.84,h-(h-top)*.18),at(.52,h-(h-top)*.04),at(0,h)]
  }
  for(const side of sides){
    let p=outline(sections[0],side)
    for(let j=1;j<sections.length;j++){
      const q=outline(sections[j],side)
      for(let i=0;i<colors.length;i++){
        const c=cab&&i>=3&&i<=5&&sections[j-1][0]<(dragon?2.15:1.85)?silver:colors[i]
        const weights=i===2?[.54,1,1,.54]:i===4?[.62,1,1,.62]:undefined
        if(side>0)m.quad(paint,c,p[i],p[i+1],q[i+1],q[i],undefined,undefined,weights)
        else m.quad(paint,c,q[i],q[i+1],p[i+1],p[i],undefined,undefined,weights)
      }
      p=q
    }
  }
  for(const index of [0,sections.length-1]){
    const row=sections[index]
    const center:V=[0,(row[2]+row[3])/2,start+row[0]]
    for(const side of sides){
      const path=outline(row,side)
      if((index===0)===(side>0))path.reverse()
      for(let j=1;j<path.length;j++)m.quad(paint,index===0&&cab?silver:seal,path[j-1],path[j],center,center)
    }
  }
}

function windscreen(m:Railcar,dragon:boolean){
  const profile=dragon?cheong:eum,start=-cabLength/2
  const dz=dragon?.5:0
  const crown=(d:number,u:number,lift:number):V=>{
    const j=profile.findIndex(p=>p[0]>=d)
    const a=profile[j-1],b=profile[j],t=(d-a[0])/(b[0]-a[0])
    const w=Math.min(skin,mix(a[1],b[1],t)),h=mix(a[2],b[2],t)
    const drop=Math.min(dragon?.59:.66,(h-mix(a[3],b[3],t))*.23)
    const r=Math.abs(u)
    const f=r<.52?r*.04/.52:r<.84?.04+(r-.52)*.14/.32:.18+(r-.84)*.32/.12
    return [w*u,h-drop*f+lift,start+d]
  }
  const panel=(a:number,b:number,left:number,right:number,lift:number):Surface=>(u,v)=>
    crown(mix(a,b,u)+dz,(v*2-1)*mix(left,right,u),lift)
  m.patch(rubber,mask,panel(1.61,6.12,.72,.56,.034),10,6)
  m.patch(rubber,0x0d151c,panel(2.65,5.22,.58,.51,.074),6,4)
  m.patch(window,glazing,panel(2.78,5.06,.54,.47,.093),6,4)
  m.patch(window,0x415f74,panel(4.73,5.05,.48,.47,.103),1,4)
  m.patch(led,0xf3fcff,panel(5.55,5.79,.132,.13,.071),1,2)
  for(const side of sides){
    const lens=(u:number,v:number)=>crown(1.79+dz+u*.81,
      side*(.60-.026*u)+(v-.5)*(.12+u*.053),.083)
    m.patch(window,0x40525c,lens,3,1)
    for(let i=0;i<4;i++){
      m.patch(i>=2?light:led,0xebfbff,(u,v)=>{
        const [x,y,z]=lens((i+.07+u*.86)/4,.09+v*.82)
        return [x,y+.011,z]
      },1,1)
    }
    const arm=[crown(2.84+dz,side*.12,.119),crown(3.24+dz,side*.36,.119),
      crown(4.40+dz,side*.45,.119)]
    m.tube(rubber,seal,arm,.022,4)
    for(const x of [.16,.25])m.patch(rubber,0x0e1519,
      (u,v)=>crown(1.84+dz+.48*u,side*x+(v-.5)*.04,.066),2,1)
    // Flush inspection covers follow the taper instead of projecting
    // square boxes out of the nose at a fixed lateral coordinate.
    const flank:Surface=(d,y)=>{
      const j=profile.findIndex(p=>p[0]>=d)
      const a=profile[j-1],b=profile[j]
      return [side*(mix(a[1],b[1],(d-a[0])/(b[0]-a[0]))+.009),y,start+d]
    }
    m.ring(rubber,0x485465,flank,1.92+dz,.99,.66,.42,.055,.023,flank,.032,1)
    m.ring(rubber,0x485465,flank,2.59+dz,1.55,.71,.39,.055,.023,flank,.032,1)
  }
  // Split cover ahead of the two lamp clusters.
  const seam=profile[4]
  const [d,w,h,b]=seam
  m.patch(rubber,seal,(u,v)=>crown(d+(u-.5)*.043,(v*2-1)*.99,.035),1,16)
  for(const side of sides)m.box(rubber,seal,[side*w,(h+b)/2,start+d],[.035,h-b-.21,.042])
  const bottom=profile[0][3]
  m.box(rubber,seal,[0,(profile[0][2]+bottom)/2,start+.003],[.018,.50,.006])
  m.round(rubber,0x0a131b,(x,y)=>[x,y,start],-.083,bottom+.143,.166,.129,.041,2)
  m.rod(alloy,0x505766,[-.065,bottom+.14,start+.023],[-.147,bottom-.028,start+.022],.02,5)
  m.patch(rubber,seal,(u,v)=>crown(.005+u*(d-.01),(v-.5)*.018,.022),9,1)
  if(!dragon)lettering(m,(x,y)=>crown(1.18+(y-1.95)*1.1,x*.68,.032),1,.72,false)
}

// Small slanted lettering, built as part of the side mesh. Read from
// left to right on either side without adding a texture or a draw call.
function lettering(m:Railcar,face:Surface,side:number,z:number,dragon:boolean){
  const point=(x:number,y:number)=>face(z-side*(x+.21*y)*.27,1.95+y*.27)
  const stroke=(x:number,y:number,u:number,v:number,w=.16,color=0x234f94)=>{
    const d=w*.5/Math.hypot(u-x,v-y),a=(v-y)*d,b=(x-u)*d
    m.quad(paint,color,point(x-a,y-b),point(x+a,y+b),point(u+a,v+b),point(u-a,v-b))
  }
  stroke(0,0,0,1,.24);stroke(.03,.42,.85,.94,.22);stroke(.14,.54,.83,.05,.22)
  stroke(.88,.88,1.86,.88,.23);stroke(1.38,.9,1.38,0,.24)
  stroke(1.94,.94,2.8,.06,.21);stroke(1.84,.06,2.98,1.17,.19,0xc53242)
  if(dragon){
    stroke(3.15,1,3.58,1);stroke(3,.78,3.72,.78);stroke(3.36,.79,3.04,.45)
    stroke(3.36,.79,3.67,.45);stroke(3.86,1,3.86,.46);stroke(3.62,.65,3.88,.65)
    stroke(4.18,.99,5,.99);stroke(4.93,.98,4.93,.77);stroke(4.2,.77,5,.77)
    stroke(4.24,.75,4.24,.55);stroke(4.19,.55,5,.55)
    stroke(4.04,.39,5.1,.39);stroke(4.41,.56,4.41,.4);stroke(4.75,.56,4.75,.4)
    for(const x of [3.48,4.59])for(const s of sides){
      stroke(x-.35,.18,x,.18+s*.17,.11);stroke(x,.18+s*.17,x+.35,.18,.11)
    }
  }else{
    for(const s of sides){
      stroke(3.02,.5,3.36,.5+s*.39,.135);stroke(3.36,.5+s*.39,3.7,.5,.135)
      stroke(4.2,.76,4.54,.76+s*.21,.12);stroke(4.54,.76+s*.21,4.88,.76,.12)
      stroke(4.54+s*.36,.29,4.54+s*.36,0,.135)
    }
    stroke(3.91,1,3.91,0);stroke(4.05,.425,5.03,.425,.12)
    for(const y of [0,.25])stroke(4.13,y,4.97,y,.12)
  }
}

function coach(m:Railcar,length:number,cab:boolean,dragon:boolean,pickup:boolean){
  shell(m,length,cab,dragon)
  if(cab)windscreen(m,dragon)
  const begin=-length/2,end=length/2
  const shift=dragon?.5:0
  const front=begin+(cab?6.65+shift:3.55),back=end-3.55
  m.bogie(front)
  m.bogie(back)
  m.box(alloy,0x566878,[0,.69,(front+back)/2],[2.87,.58,back-front-3.38])
  for(const side of sides){
    const face=sideAt(side*(skin+.009))
    const view=sideAt(side*half)
    if(cab){
      const t=begin+shift
      m.quad(window,0x385061,[side*1.54,2.46,t+3.89],[side*1.574,2.94,t+4.67],
        [side*1.574,3.03,t+5.43],[side*1.574,2.55,t+5.36])
      m.box(rail,0x738392,[side*1.56,1.37,t+5.68],[.026,.42,.036])
      m.quad(rubber,seal,face(t+5.66,1.58),face(t+5.70,1.58),face(t+7.63,3.33),face(t+7.58,3.33))
      lettering(m,view,side,t+7.12+side*.72,dragon)
    }
    const door=begin+(cab?8.52+shift:1.62)
    for(const z of [door,end-1.62]){
      m.ring(rubber,seal,face,z,2.29,.98,2.29,.135,.043,face,.09,1)
      m.round(window,glazing,view,z,2.68,.56,.57,.10,1)
      m.sheet(alloy,0xc1ccd3,view,z-.29,1.77,z-.063,1.816)
    }
    const first=door+1.22,last=end-2.91
    const windows=cab?(dragon?11:12):(dragon?18:19)
    const pitch=(last-first)/(windows-1)
    for(let i=0;i<windows;i++){
      const z=first+pitch*i
      m.round(window,0x273f4e,face,z,2.60,pitch*.81,.82,.12,1)
      m.sheet(monitor,i%4===1?0x597284:0x83969e,view,z-pitch*.344,2.37,z+pitch*.344,2.91)
      m.sheet(monitor,0xc0cccf,view,z-pitch*.28,2.91,z+pitch*.28,2.96)
    }
  }
  for(const z of cab?[end-.075]:[begin+.075,end-.075])
    m.box(rubber,seal,[0,2.39,z],[2.52,2.8,.15])
  m.box(alloy,0x8195a4,[0,4.11,cab?3.51:0],[1.5,.11,3.6])
  if(cab){
    m.box(alloy,0x434d57,[0,4.11,begin+8.91+shift],[1.16,.141,1.27])
    for(const z of [10.64,11.51])
      m.rod(paint,0xb1bed2,[0,4.08,begin+z],[0,4.25,begin+z],.109,7,.063)
  }
  if(pickup)m.pantograph(-7.7,1,4.08)
}

function formation(dragon:boolean):IntercityCar[]{
  const count=dragon?8:6
  const pitch=((dragon?199.1:150.5)-2*cabLength)/(count-2)
  const cab=(m:Railcar)=>coach(m,cabLength,true,dragon,false)
  const motor=(m:Railcar)=>coach(m,pitch,false,dragon,false)
  const pickup=(m:Railcar)=>coach(m,pitch,false,dragon,true)
  return Array.from({length:count},(_,i)=>{
    const end=Math.min(i,count-i-1)
    return {length:end?pitch:cabLength,build:end===0?cab:end===1?pickup:motor,reverse:i>=count/2}
  })
}
export const emuCars:Record<'eum'|'cheongryong',IntercityCar[]>={
  eum:formation(false),cheongryong:formation(true)
}
