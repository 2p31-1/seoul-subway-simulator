import type {Platform} from '../course.ts'
import {type Batch,HALF,PI} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {dangsanConcourse} from './dangsan-concourse.ts'
import {underpassSteps} from './platform-access.ts'
import type {signs} from './signs.ts'

type Signs=ReturnType<typeof signs>

// Dangsan, Line 2. The inner-circle platform photographs show a clear run
// between the PSDs and the perimeter posts. Repeat that section opposite.
// The blue folded eaves and paired translucent roof strips are visible in
// https://data.si.re.kr/photo/05t00203db3000 and /photo/05t00204db6000.
// Outer-circle driver's view gPu-4oOsXZc 24:21–24:42 and side view
// 8NF0WlOcXkQ 00:24–00:27 constrain the roof and north end cabinets.
// Dimensions and bay counts are estimates, in metres from the railhead.
const trim=0x225491, frame=0xb9b8a9, sash=0x292828, tile=0xabcddb

// Seoul Metro station guide, OA-11984, 237. Stair halls at both
// ends of the upper platform, elevators farther towards each headwall.
export const dangsanAccess=(st:Platform)=>[st.d-44,st.d+44]

export function dangsanStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number){
  const a=st.d-st.half,z=st.d+st.half,c=gap/2
  const dir=b.course.dir
  const bays=2*Math.round(st.half/6),pitch=(z-a)/bays
  dangsanConcourse(b,st,aprons,labels,f,gap)
  for(const {left,right,fence:s} of aprons){
    const wall=s<0?left:right,mid=(left+right)/2
    const radius=Math.abs(wall-c)
    const x=(u:number)=>wall-s*u
    const y=(u:number)=>5.5+1.86*u/(radius-1.85)
    for(const d of [a,z]){
      b.box('cement',d,mid,(f-1.36)/2,right-left,f+1.36,.14,0x858685)
      for(let i=0;i<4;i++)b.box('steel',d,mid,f+.18+.31*i,right-left,.04,.04,0x999a9c)
      for(let i=0;i<6;i++)b.box('steel',d,left+.07+i*(right-left-.14)/5,f+.56,.047,1.13,.06,0x8b9291)
    }
    const north=st.d+dir*(st.half-1.32)
    for(const offset of [1.15,1.96]){
      b.box('base',north,x(offset),f+1.17,.77,2.34,.78,0xcccac4)
      b.box('paint',north-dir*.397,x(offset),f+1.17,.722,2.22,.027,0xe4e2d9)
      b.box('steel',north-dir*.418,x(offset+.235),f+1.18,.054,.178,.022,0x70716c)
      for(let k=0;k<5;k++)b.box('steel',north-dir*.417,x(offset),f+.18+.039*k,.57,.018,.019,0x817f7b)
    }
    // Louvered wall over the horizontal blue-tile dado and black sashes.
    b.sweep('base',a,z,[[wall,f+1.15],[x(-.075),f+1.15],[x(-.075),-1.36],[x(.13),-1.36],[x(.13),f+1.15]],0xb3b5b3)
    for(const h of [-1.01,-.23,.55,1.33,2.11])b.sweep('base',a,z,[[x(-.083),h],[x(-.083),h+.021]],0x71736f)
    // 33 short edges and ten long edges in the tile material.
    for(let k=0;k<7;k++){
      const t=k*.15
      const shade=k===2?0x94b3d9:tile
      b.sweep('tile',a,z,[[x(.14),f+.1+t],[x(.14),f+.25+t]],shade,2.45)
    }
    b.sweep('rubber',a,z,[[x(.15),f],[x(.15),f+.105]],sash)
    b.sweep('glass',a,z,[[x(.065),f+1.15],[x(.065),f+2.77]],0xc7c1be)
    for(const h of [1.15,2.77])b.sweep('base',a,z,[[wall,f+h-.04],[x(.145),f+h-.04],[x(.145),f+h+.04],[wall,f+h+.04]],sash)
    b.sweep('base',a,z,[[wall,f+2.81],[wall,5.5]],0x636564)
    for(let j=0;j<12;j++){
      const h=f+2.82+j*.124
      b.sweep('base',a,z,[[x(.145),h],[x(.145),h+.023],[x(.012),h+.112]],0xc7c6b9)
    }
    // A shallow gable spans the two tracks. The translucent
    // section runs over the walking lane.
    const ridge=radius-1.85
    for(const [u,v] of [[-.46,1.84],[1.84,4.13],[4.13,ridge],[ridge,radius]]){
      const clear=u===1.84
      const high=v===radius?7.91:y(v)
      b.sweep(clear?'glass':'base',a,z,[[x(u),y(u)],[x(v),high]],clear?0xd5d6df:0x777879)
      b.sweep('base',a,z,[[x(u),y(u)-.19],[x(u),y(u)+.025],[x(u+.085),y(u)+.025],[x(u+.085),y(u)-.19]],frame)
      for(const d of [a,z])b.rod('paint',b.coord(d,x(u),y(u)-.16),b.coord(d,x(v),high-.16),.097,trim,.35)
    }
    b.sweep('paint',a,z,[[x(-.47),5.43],[x(-.47),4.57],[x(-.31),4.57]],trim)
    for(const u of [.45,.53,.61,.69,.77,3.94,4.02,4.1]){
      const h=y(u)-.33
      b.sweep('steel',a,z,[[x(u),h],[x(u+.021),h-.042],[x(u+.048),h],[x(u),h]],0x69675f)
    }
    for(let i=0;i<=bays;i++){
      const d=a+i*pitch
      b.box('paint',d,x(.16),(f+5.49)/2,.36,5.49-f,.37,0xd5d6c6)
      b.box('rubber',d,x(.16),f+.086,.38,.172,.39,sash)
      b.rod('base',b.coord(d,x(.2),4.84),b.coord(d,x(1.33),y(1.33)-.16),.09,frame,.16)
      b.rod('base',b.coord(d,wall,5.35),b.coord(d,x(ridge),7.21),.099,frame,.21)
      b.rod('base',b.coord(d,x(ridge),7.21),b.coord(d,c,7.76),.099,frame,.21)
      b.rod('steel',b.coord(d,x(.1),4.99),b.coord(d,x(4.35),y(4.35)-.14),.041,0x787868,.093)
      for(const u of [.63,4.02]){
        b.box('steel',d,x(u),y(u)-.386,.52,.047,.065,frame)
        for(const k of [-1,1])b.box('steel',d,x(u+k*.23),y(u)-.199,.027,.372,.062,frame)
      }
      for(const k of [-1,1]){
        b.rod('rubber',b.coord(d+dir*k*.056,x(.63),y(.63)-.326),b.coord(d+dir*k*.056,x(1.71),y(1.71)-.407),.017,sash,0)
        b.rod('rubber',b.coord(d+dir*k*.056,x(1.71),y(1.71)-.407),b.coord(d+dir*k*.056,x(4.02),y(4.02)-.339),.017,sash,0)
      }
      b.box('base',d,x(.425),f+2.68,.17,.36,.48,0x55564e)
      b.box('lamp',d,x(.52),f+2.68,.033,.31,.42,0xfff8dc,0,0,-s*.31)
      if(i===bays)continue
      for(let j=1;j<5;j++){
        const at=d+j*pitch/5
        b.box('base',at,x(.076),f+1.96,.105,1.6,.072,sash)
        b.box('base',at,x(.072),4.695,.16,1.59,.055,frame)
        if(j===2){
          const length=pitch/5-.087
          for(const h of [1.29,2.66])b.box('base',at+pitch/10,x(.13),f+h,.058,.054,length,sash)
          for(const o of [-.5,.5])b.box('base',at+pitch/10+o*length,x(.13),f+1.975,.058,1.42,.054,sash)
          b.box('steel',at+pitch/10,x(.183),f+1.32,.055,.039,.19,frame)
        }
      }
      for(let j=1;j<20;j++){
        const at=d+j*pitch/20
        b.rod('base',b.coord(at,x(1.84),y(1.84)-.03),b.coord(at,x(4.13),y(4.13)-.03),.024,0xbdbcc1,.046)
        if(j%2===0)b.rod('base',b.coord(at,x(4.13),y(4.13)-.03),b.coord(at,x(ridge),7.33),.022,0x595956,.057)
      }
      if((dir>0?i:bays-i)%3===1)camera(b,d,x(4.14),y(4.14)-.11,f)
      const bay=dir>0?i:bays-1-i
      if(bay%3===2){
        b.box('base',d,x(3.82),5.845,.148,.369,.174,0xc4c4b9)
        b.pole('steel',d,x(3.82),6.097,.016,.198,frame)
        for(const k of [-1,1])b.box('rubber',d+k*.09,x(3.82),5.848,.119,.325,.015,sash)
      }
      const at=d+pitch/2
      if(Math.abs(Math.abs(at-st.d)-44)<11||Math.abs(Math.abs(at-st.d)-64)<5)continue
      if(bay%3===0)seat(b,labels,at,wall,s,f,s!==st.side)
      if(bay%6===1&&s===st.side)board(b,labels,at,mid,f,s)
      if(bay%6===4)guide(b,labels,at,mid,f,s,s!==st.side)
    }
    for(const d of dangsanAccess(st))entrance(b,labels,d,mid,s,f)
    for(const o of [-1,1])lift(b,st.d+o*64,mid,f,o)
  }
}

// Window-mounted green wayfinding rail, timber slats and brushed feet.
function seat(b:Batch,labels:Signs,d:number,wall:number,s:number,f:number,far:boolean){
  const x=(u:number)=>wall-s*u
  b.box('paint',d,x(.26),f+1.79,.071,.205,5.16,0x1d6f46)
  for(const h of [1.69,1.89])b.box('steel',d,x(.26),f+h,.084,.017,5.19,0xbcbcb9)
  const park=far?labels.farHangang:labels.hangang
  if(park){
    b.box('rubber',d+s*1.386,x(.19),f+.585,.086,1.024,.704,0x202124)
    b.face(park,d+s*1.386,x(.24),f+.585,.66,.98,-s*HALF)
  }
  for(const o of [-1,1]){
    b.box('steel',d+o*1.84,x(.245),f+.875,.086,1.75,.086,0xb6b7b6)
    for(const h of [.24,1.048])b.box('steel',d+o*1.84,x(.186),f+h,.111,.052,.091,0xaaa69c)
    b.box('steel',d+o*1.84,x(.245),f+.028,.175,.055,.165,0x999a99)
    b.box('steel',d+o*.73,x(.53),f+.205,.423,.41,.077,0x93938b)
    b.box('steel',d+o*.73,x(.293),f+.594,.068,.406,.058,0x90908e)
  }
  b.face(labels.nameFor(far),d,x(.305),f+1.79,5.16,.61,-s*HALF)
  for(let j=0;j<4;j++)b.box('base',d,x(.337+j*.132),f+.445,.127,.085,1.94,j%2===0?0x976837:0xb3804e)
  b.box('base',d,x(.34),f+.774,.061,.179,1.94,0x956837)
  for(const o of [-1,1])b.box('rubber',d+o*.729,x(.374),f+.777,.009,.024,.024,sash)
  b.face('shadow',d,x(.543),f+.024,1.33,2.5,0,0xffffff,-HALF)
}

function camera(b:Batch,d:number,x:number,h:number,f:number){
  const y=f+2.48
  b.pole('base',d,x,(h+y)/2,.023,h-y,frame)
  b.pole('paint',d,x,y,.109,.157,0xddd9cc)
  b.pole('rubber',d,x,y-.113,.071,.077,0x191c22)
  b.box('steel',d,x,h-.086,.18,.167,.25,0x717474)
}

function board(b:Batch,labels:Signs,d:number,x:number,f:number,s:number){
  const y=f+2.69
  b.box('rubber',d,x,y,2.47,.722,.188,0x26272d)
  for(const o of [-1,1]){
    b.face(labels.led,d+o*.099,x,y,2.35,.626,o>0?PI:0)
    const top=6.2-s*o*.193
    b.pole('rubber',d,x+o*.78,(top+y)/2,.029,top-y,sash)
  }
}

function guide(b:Batch,labels:Signs,d:number,x:number,f:number,s:number,far:boolean){
  const y=f+2.61
  b.box('base',d,x,y,3.64,.396,.115,0xd6d6c9)
  for(const o of [-1,1]){
    const face=o>0?PI:0
    b.face(far?labels.farPlatform??labels.platform:labels.platform,d+o*.062,x,y,3.54,.35,face)
    const top=6.2-s*o*.286
    b.pole('steel',d,x+o*1.16,(top+y)/2,.014,top-y,frame)
  }
}

function entrance(b:Batch,labels:Signs,d:number,x:number,s:number,f:number){
  const dir=b.course.dir
  underpassSteps(b,d,x,f,dir)
  b.box('bumps',d-dir*7.33,x,f+.014,2.18,.025,.4,0xffffff)
  b.box('ribs',d-dir*7.73,x-s*.93,f+.015,1.71,.024,.3,0xffffff)
  for(const o of [-1,1]){
    const q=x+o*1.095
    b.sweep('tile',d-7,d+7,[[q-o*.065,f],[q-o*.065,f+.92],[q+o*.065,f+.92],[q+o*.065,f]],tile,2.45)
    b.box('steel',d,q,f+.94,.154,.047,14.1,0xb2b4b3)
    b.box('glass',d,q,f+1.842,.032,1.75,13.98,0xaad2c7)
    b.box('steel',d,q,f+2.8,.157,.195,14.1,0xb4b3ac)
    for(let i=0;i<=7;i++)b.box('steel',d+dir*(-7+2*i),q,f+1.84,.078,1.79,.073,0x82827d)
    b.pipe('steel',d-7.12,d+7.12,q-o*.154,f+.82,.032,0xbfc0b9)
    for(let i=0;i<=7;i++)b.box('steel',d+dir*(-7+2*i),q-o*.094,f+.82,.133,.036,.043,frame)
    b.box('steel',d-dir*7,q,f+.47,.141,.94,.057,frame)
    b.box('glass',d,q+o*.029,f+1.257,.012,.568,13.98,0x3cd49a)
    b.box('steel',d,q,f+1.55,.079,.044,13.97,0x595e5c)
    for(let i=0;i<3;i++){
      const at=d-dir*(6.66-.655*i)
      b.box('paint',at,q+o*.031,f+1.254,.028,.49,.623,0x65a787)
      b.box('base',at,q+o*.047,f+1.008,.055,.048,.64,sash)
      b.box('steel',at,q+o*.078,f+1.041,.055,.035,.132,frame)
      b.box('base',at+dir*.321,q+o*.039,f+1.247,.049,.562,.039,sash)
    }
    b.box('paint',d-dir*5.7,q+o*.076,f+.554,.018,.32,.73,0xe0e3df)
    for(let k=0;k<4;k++)b.box('base',d-dir*5.7,q+o*.088,f+.473+k*.051,.012,.013,.519,0x777d83)
  }
  b.box('base',d,x,f+2.875,2.19,.07,14.08,0xb8b8ae)
  for(let j=0;j<16;j++)b.box('base',d,x-.99+.132*j,f+2.827,.017,.024,14,0x767674)
  for(const step of [-5.95,-1.95,2.05,6.05])b.box('lamp',d+dir*step,x,f+2.776,1.29,.061,.101,0xfff9df)
  b.box('tile',d+dir*6.99,x,f+.47,2.2,.94,.112,tile)
  b.box('glass',d+dir*6.99,x,f+1.846,2.17,1.809,.041,0x92b6b2)
  b.box('steel',d+dir*6.99,x,f+2.8,2.29,.19,.15,frame)
  b.box('base',d-dir*7.11,x,f+2.646,2.35,.567,.171,0xb7b6ad)
  b.face(labels.exit,d-dir*7.205,x,f+2.646,2.27,.529,dir>0?0:PI)
  // Emergency phone and coffee machine by the glazed stair enclosure.
  const post=x+s*1.227
  b.box('paint',d-dir*6.15,post,f+2.196,.108,.377,.372,0xa13631)
  b.box('base',d-dir*6.15,post+s*.061,f+2.19,.059,.2,.068,0xf3f2e9,0,.46,0)
  b.box('steel',d-dir*6.15,post,f+2.535,.049,.379,.04,0xadb2b2)
  b.box('steel',d-dir*6.15,x+s*1.16,f+2.732,.17,.064,.042,0xaab0ae)
  b.pole('paint',d-dir*7.48,x+s*1.42,f+.304,.116,.552,0xb42f30)
  b.pole('rubber',d-dir*7.48,x+s*1.42,f+.588,.055,.088,sash)
  b.box('steel',d-dir*7.48,x+s*1.42,f+.654,.237,.034,.035,frame)
  const machine=x+s*2.12
  b.box('base',d+dir*8.38,machine,f+.95,.8,1.9,.72,0x8c7962)
  b.box('paint',d+dir*8.38,machine-s*.406,f+.95,.021,1.84,.68,0xbd822c)
  b.box('rubber',d+dir*8.38,machine-s*.422,f+1.249,.016,.445,.61,sash)
  b.box('steel',d+dir*8.38,machine-s*.433,f+.78,.032,.197,.362,0x434444)
  for(let i=0;i<6;i++)b.box('light',d+dir*(8.16+.088*i),machine-s*.434,f+1.286,.015,.051,.046,0xc0de98)
}

// Static enclosures. The door faces the nearest stair landing.
function lift(b:Batch,d:number,x:number,f:number,o:number){
  for(const side of [-1,1]){
    b.box('glass',d,x+side*1.04,f+1.42,.036,2.84,2.37,0x8bb3ad)
    b.box('steel',d,x+side*1.04,f+.215,.092,.43,2.39,0xbebfbe)
    for(const k of [-1,1])b.box('steel',d+k*1.18,x+side*1.04,f+1.42,.094,2.84,.095,0xa0a39c)
    b.box('base',d-o*1.18,x+side*.31,f+1.09,.61,2.18,.1,0x777c77)
    b.box('steel',d-o*1.18,x+side*.83,f+1.09,.417,2.18,.127,0xbabeba)
  }
  b.box('glass',d+o*1.18,x,f+1.42,2.07,2.84,.045,0x85a299)
  b.box('steel',d-o*1.18,x,f+2.44,2.1,.52,.122,0xb2b6af)
  b.box('light',d-o*1.248,x,f+2.42,.36,.14,.027,0x4c735d)
  b.box('steel',d,x,f+2.799,2.21,.202,2.54,0x989d98)
  b.box('bumps',d-o*1.625,x,f+.014,1.32,.026,.324,0xffffff)
}
