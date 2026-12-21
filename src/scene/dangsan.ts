import type {Platform} from '../course.ts'
import {type Batch,HALF,PI} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {dangsanConcourse} from './dangsan-concourse.ts'
import {underpassSteps} from './platform-access.ts'
import type {signs} from './signs.ts'

type Signs=ReturnType<typeof signs>

// Dangsan, Line 2. The inner-circle platform photographs show a clear run
// between the PSDs and the perimeter posts. The two platform faces have
// different vending banks, sign layouts and advertising runs. See
// docs/seoul-dangsan-platform.md for photographs and placement estimates.
// The blue folded eaves and paired translucent roof strips are visible in
// https://data.si.re.kr/photo/05t00203db3000 and /photo/05t00204db6000.
// Outer-circle driver's view gPu-4oOsXZc 24:21–24:42 and side view
// 8NF0WlOcXkQ 00:24–00:27 constrain the roof and north end cabinets.
// Dimensions and bay counts are estimates, in metres from the railhead.
const trim=0x225491, frame=0xb9b8a9, sash=0x292828, tile=0xabcddb

export function dangsanStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number){
  const a=st.d-st.half,z=st.d+st.half,c=gap/2
  const dir=b.course.dir
  const bays=2*Math.round(st.half/6),pitch=(z-a)/bays
  dangsanConcourse(b,st,aprons,labels,f,gap)
  for(const {left,right,fence:s} of aprons){
    const wall=s<0?left:right,mid=(left+right)/2
    const inner=s*dir<0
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
    const portal=st.d-dir*31.75
    hall(b,labels,portal,wall,s,f,5.75,inner)
    extensions(b,st,labels,wall,s,f,inner)
    // The transfer area has additional round supports. Keep the rest
    // of the platform clear between the stairs and the screen doors.
    for(const k of [-14,-12,-10,-7,-5]){
      const post=st.d+dir*k*pitch,h=y(2.53)-.12
      b.pole('steel',post,x(2.53),(h+f)/2,.249,h-f,0xafada5)
      b.pole('steel',post,x(2.53),f+.028,.265,.056,0x676866)
      b.pole('steel',post,x(2.53),f+2.694,.26,.076,0x7a7b78)
      b.box('paint',post,x(2.895),f+2.285,.26,.25,.071,0xa32430)
      b.box('base',post,x(2.895),f+2.285,.051,.145,.08,0xf6efe0,0,0,.47)
      for(const o of [-1,1]){
        b.box('base',post+o*.305,x(2.53),f+2.704,.22,.247,.135,0x616460)
        b.box('light',post+o*.383,x(2.53),f+2.704,.175,.19,.03,0xecebe3)
      }
    }
    const sos=st.d+dir*12.24
    b.box('steel',sos,x(.289),f+.869,.294,1.738,.386,0x95958f)
    b.box('paint',sos,x(.447),f+.869,.033,1.702,.342,0xb44042)
    b.box('steel',sos,x(.469),f+1.115,.028,.611,.241,0xb3b3ae)
    b.box('paint',sos,x(.488),f+1.255,.018,.228,.117,0x343a38)
    b.box('base',sos,x(.468),f+.304,.014,.244,.092,0xf7ede5)
    const windows=[[-st.half,-90.35],[-84.65,-58],[-26,21],[63,st.half]]
    const closesWall=(d:number,margin:number)=>{
      const t=(d-st.d)*dir
      return windows.some(([lo,hi])=>lo+margin<t&&t<hi-margin)
    }
    for(const [lo,hi] of windows){
      const start=st.d+(dir>0?lo:-hi),stop=st.d+(dir>0?hi:-lo)
      // Louvered wall over the horizontal blue-tile dado and black sashes.
      b.sweep('base',start,stop,[[wall,f+1.15],[x(-.075),f+1.15],[x(-.075),-1.36],[x(.13),-1.36],[x(.13),f+1.15]],0xb3b5b3)
      for(const h of [-1.01,-.23,.55,1.33,2.11])b.sweep('base',start,stop,[[x(-.083),h],[x(-.083),h+.021]],0x71736f)
      // 33 short edges and ten long edges in the tile material.
      for(let k=0;k<7;k++){
        const t=k*.15
        const shade=k===2?0x95b6da:tile
        b.sweep('tile',start,stop,[[x(.14),f+.1+t],[x(.14),f+.25+t]],shade,2.45)
      }
      b.sweep('rubber',start,stop,[[x(.15),f],[x(.15),f+.105]],sash)
      b.sweep('glass',start,stop,[[x(.065),f+1.15],[x(.065),f+2.77]],0xc7c1be)
      for(const h of [1.15,2.77])b.sweep('base',start,stop,[[wall,f+h-.04],[x(.145),f+h-.04],[x(.145),f+h+.04],[wall,f+h+.04]],sash)
    }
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
      b.sweep(clear?'dangsan-skylight':'base',a,z,[[x(u),y(u)],[x(v),high]],clear?0xfffdf9:0x777879)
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
      b.box('base',d,x(.16),4.684,.369,1.602,.376,0xb5b3a7)
      if(closesWall(d,-.1)){
        b.box('paint',d,x(.16),(f+5.49)/2,.36,5.49-f,.37,0xb1cbb6)
        b.box('rubber',d,x(.16),f+.086,.38,.172,.39,sash)
      }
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
      if(closesWall(d,-.1)){
        b.box('base',d,x(.425),f+2.68,.17,.36,.48,0x55564e)
        b.box('light',d,x(.52),f+2.68,.033,.31,.42,0xfff7e0,0,0,-s*.31)
        b.box('paint',d,x(.348),f+.322,.028,.19,.215,0xdaddd3)
        b.box('light',d,x(.369),f+.322,.016,.146,.177,0x60a687)
        for(const k of [-1,1])b.box('light',d-dir*.021,x(.381),f+.322+k*.022,.012,.017,.071,0xe7fff5,0,k*.68,0)
      }
      if(i===bays)continue
      const at=d+pitch/2
      for(let j=1;j<5;j++){
        const at=d+j*pitch/5
        b.box('base',at,x(.072),4.695,.16,1.59,.055,frame)
        if(!closesWall(at,.05))continue
        b.box('base',at,x(.076),f+1.96,.105,1.6,.072,sash)
        if(j===2&&closesWall(at+pitch/10,pitch/10)){
          const length=pitch/5-.087
          for(const h of [1.29,2.66])b.box('base',at+pitch/10,x(.13),f+h,.058,.054,length,sash)
          for(const o of [-.5,.5])b.box('base',at+pitch/10+o*length,x(.13),f+1.975,.058,1.42,.054,sash)
          b.box('steel',at+pitch/10,x(.183),f+1.32,.055,.039,.19,frame)
        }
      }
      for(let j=1;j<20;j++){
        const at=d+j*pitch/20
        b.rod('base',b.coord(at,x(1.84),y(1.84)-.06),b.coord(at,x(4.13),y(4.13)-.06),.041,0xd5d6cd,.082)
        if(j%2===0)b.rod('base',b.coord(at,x(4.13),y(4.13)-.03),b.coord(at,x(ridge),7.33),.022,0x595956,.057)
      }
      if((dir>0?i:bays-i)%3===1)camera(b,d,x(4.14),y(4.14)-.11,f)
      const bay=dir>0?i:bays-1-i
      if(bay%3===2){
        b.box('base',d,x(3.82),5.845,.148,.369,.174,0xc4c4b9)
        b.pole('steel',d,x(3.82),6.097,.016,.198,frame)
        for(const k of [-1,1])b.box('rubber',d+k*.09,x(3.82),5.848,.119,.325,.015,sash)
      }
      const t=(at-st.d)*dir
      if(!closesWall(at,2.62)||Math.abs(t+66)<3.3||Math.abs(t-15.6)<3.3||inner&&Math.abs(t-2.95)<5.5)continue
      if(bay%3===0&&Math.abs(t)<99)seat(b,labels,at,wall,s,f,s!==st.side,inner)
      if(bay%6===1&&s===st.side)board(b,labels,at,mid,f,s)
      if(bay%6===4)guide(b,labels,at,mid,f,s,s!==st.side)
    }
  }
}

// 3F plan, Seoul Metro drawing 237. In the upper plan the three
// staircases sit in extensions beyond the long window wall. The last
// two descend towards a common 2F landing.
function extensions(b:Batch,st:Platform,labels:Signs,wall:number,s:number,f:number,inner:boolean){
  const dir=b.course.dir
  const x=(u:number)=>wall+s*u
  for(const [t,step] of [[-47.5,1],[32,1],[52,-1]]){
    const d=st.d+dir*t
    entrance(b,labels,d,x(1.32),s,f,dir*step)
    for(const k of [-1,1]){
      const side=x(1.32+k*1.239)
      b.box('cement',d,side,(f-1.36)/2,.162,f+1.36,14,0x9c9e97)
      b.box('steel',d,side,f+.068,.162,.136,14,0x75797a)
      b.box('base',d,side,f+2.846,.217,.122,14,frame)
    }
    const mouth=d-dir*step*8.18
    b.box('ribs',mouth,x(-2.083),f+.012,5.73,.016,.28,0xffffff)
    b.box('bumps',mouth,x(-4.86),f+.018,.41,.017,.34,0xffffff)
    b.box('steel',mouth,x(.035),f+2.717,.172,.215,2.32,frame)
    b.box('light',mouth,x(-.061),f+2.68,.027,.121,.298,0x359760)
  }
  // Cover the 2F landings and continue the outside skin around them.
  for(const [a,z] of [[-58,-54.5],[-40.5,-37.5],[21,25],[39,45],[59,63]]){
    const d=st.d+dir*(a+z)/2
    const len=z-a
    b.box('cement',d,x(1.32),(f-1.36)/2,2.64,f+1.36,len,0xb1b2aa)
    b.box('base',d,x(1.32),f+2.846,2.64,.122,len,frame)
    b.box('tile',d,x(2.588),f+.485,.104,.97,len,tile)
    b.box('glass',d,x(2.588),f+1.89,.048,1.84,len,0xa7c3c2)
    b.box('steel',d,x(2.588),f+.961,.124,.057,len,sash)
    if(a===-58||a===21||a===59){
      for(let j=0;j<5;j++){
        const at=d+(j-2)*len/5
        const width=len/5-.043
        b.box('paint',at,x(2.562),f+1.886,.038,1.784,width,0x65a790)
        b.box('base',at,x(2.518),f+1.279,.061,.526,width,0x4a514b)
        b.box('paint',at,x(2.48),f+1.278,.026,.389,width-.102,0x80b38c)
        b.box('steel',at,x(2.442),f+1.134,.089,.036,.153,frame)
      }
      b.box('steel',d,x(2.462),f+1.563,.079,.051,len,frame)
      b.box('steel',d,x(2.462),f+.967,.079,.037,len,frame)
      for(const k of [-1,1])b.box('light',d+k*.873,x(1.36),f+2.749,1.64,.077,.184,0xfff9ef)
    }
    for(const k of [-1,0,1])b.box('steel',d+k*(len/2-.04),x(2.588),f+1.865,.105,1.81,.078,frame)
  }
  for(const t of [-58,-37.5,21,63]){
    b.box('tile',st.d+dir*t,x(1.32),f+.485,2.64,.97,.08,tile)
    b.box('glass',st.d+dir*t,x(1.32),f+1.89,2.64,1.84,.044,0xa7c3c2)
    b.box('steel',st.d+dir*t,x(1.32),f+.961,2.64,.057,.116,sash)
  }
  // Line 2 lift beside the north stairs, separate Line 9 lift in
  // the glazed projection near the south end of the station.
  lift(b,st.d+dir*50,x(-1.41),f,-dir)
  const d=st.d-dir*87.5
  b.box('cement',d,x(1.79),f-.308,3.58,.616,5.7,0x939894)
  b.box('base',d,x(1.79),f+3.643,3.58,.168,5.7,0x878b8e)
  b.box('glass',d,x(3.53),f+1.793,.045,3.58,5.7,0x70a495)
  b.box('steel',d,x(3.53),f+.29,.091,.58,5.7,0x72777a)
  b.pipe('steel',d-2.835,d+2.835,x(3.36),f+.959,.036,frame)
  for(const k of [-1,0,1])b.box('steel',d+k*1.418,x(3.53),f+1.79,.083,3.58,.087,frame)
  for(const k of [-1,1]){
    b.box('steel',d+k*2.835,x(1.79),f+.29,3.58,.58,.065,0x72777a)
    b.box('steel',d+k*2.835,x(1.79),f+1.79,.091,3.58,.104,frame)
    b.box('glass',d+k*2.835,x(1.79),f+1.793,3.58,3.58,.034,0x70a495)
    b.box('steel',d+k*2.835,x(3.53),f+1.793,.105,3.58,.11,frame)
  }
  lift(b,d-dir*1.42,x(2.12),f,-dir)
  if(inner){
    const store=st.d+dir*2.95
    b.box('tile',store,x(-1.44),f+1.433,2.88,2.866,5.22,tile)
    b.box('steel',store,x(-1.44),f+2.924,2.97,.119,5.25,frame)
    b.box('base',store,x(-2.895),f+1.056,.078,2.112,.959,0x787c78)
    b.box('paint',store,x(-2.94),f+1.047,.028,2.044,.899,0xbdbcb6)
    b.box('steel',store+dir*.326,x(-2.985),f+.946,.09,.045,.124,frame)
    for(let i=0;i<6;i++)b.box('steel',store,x(-2.959),f+.12+.051*i,.018,.03,.664,0x797a78)
  }
  vending(b,st.d-dir*66,x(-.81),s,f,inner)
  vending(b,st.d+dir*15.6,x(-.81),s,f,inner)
}

// Window-mounted green wayfinding rail, timber slats and brushed feet.
function seat(b:Batch,labels:Signs,d:number,wall:number,s:number,f:number,far:boolean,inner:boolean){
  const x=(u:number)=>wall-s*u
  b.box('paint',d,x(.26),f+1.79,.071,.205,5.16,0x1d6f46)
  for(const h of [1.69,1.89])b.box('steel',d,x(.26),f+h,.084,.017,5.19,0xbcbcb9)
  const side=inner?s:-s
  const park=far?labels.farHangang:labels.hangang
  if(park){
    b.box('rubber',d+side*1.386,x(.19),f+.585,.086,1.024,.704,0x202124)
    b.face(park,d+side*1.386,x(.24),f+.585,.66,.98,-s*HALF)
  }
  for(const o of [-1,1]){
    b.box('steel',d+o*1.84,x(.245),f+.875,.086,1.75,.086,0xb6b7b6)
    for(const h of [.24,1.048])b.box('steel',d+o*1.84,x(.186),f+h,.111,.052,.091,0xaaa69c)
    b.box('steel',d+o*1.84,x(.245),f+.028,.175,.055,.165,0x999a99)
    b.box('steel',d+o*.73,x(.53),f+.205,.423,.41,.077,0x93938b)
    b.box('steel',d+o*.73,x(.293),f+.594,.068,.406,.058,0x90908e)
  }
  // The socket and the bench fixing plate sit just above the skirting.
  b.box('paint',d-side*1.33,x(.164),f+.294,.046,.123,.098,0xe2dfd6)
  for(const k of [-1,1])b.box('rubber',d-side*1.33+k*.017,x(.19),f+.294,.009,.016,.013,0x504f4c)
  b.face(labels.nameFor(far),d,x(.305),f+1.79,5.16,.61,-s*HALF)
  for(let j=0;j<4;j++)b.box('base',d,x(.337+j*.132),f+.445,.127,.085,1.94,j%2===0?0x936b41:0x9c744b)
  b.box('base',d,x(.794),f+.445,.034,.026,1.94,0x926a43)
  for(const k of [-1,1]){
    b.box('base',d,x(.793),f+.445+k*.023,.023,.025,1.94,0x85613f,0,0,k*.59)
    for(const h of [.734,.815])b.box('rubber',d+k*.732,x(.374),f+h,.01,.023,.022,sash)
  }
  b.box('base',d,x(.34),f+.774,.061,.179,1.94,0x956837)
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

function entrance(b:Batch,labels:Signs,d:number,x:number,s:number,f:number,dir:number){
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
  // Emergency phone facing the platform.
  const post=x-s*1.227
  b.box('paint',d-dir*6.15,post,f+2.196,.108,.377,.372,0xa13631)
  b.box('base',d-dir*6.15,post-s*.061,f+2.19,.059,.2,.068,0xf3f2e9,0,.46,0)
  b.box('steel',d-dir*6.15,post,f+2.535,.049,.379,.04,0xadb2b2)
  b.box('steel',d-dir*6.15,x-s*1.16,f+2.732,.17,.064,.042,0xaab0ae)
  b.pole('paint',d-dir*7.48,x-s*1.42,f+.304,.116,.552,0xb42f30)
  b.pole('rubber',d-dir*7.48,x-s*1.42,f+.588,.055,.088,sash)
  b.box('steel',d-dir*7.48,x-s*1.42,f+.654,.237,.034,.035,frame)
}

function vending(b:Batch,d:number,machine:number,s:number,f:number,inner:boolean){
  const dir=b.course.dir
  if(!inner){
    const other=d+dir*1.1
    b.box('paint',other,machine,f+.95,.799,1.92,1.35,0x226645)
    b.box('rubber',other,machine-s*.407,f+1.095,.024,1.42,1.197,0x253839)
    b.box('glass',other,machine-s*.461,f+1.095,.018,1.406,1.186,0xaad5cd)
    for(const k of [-1,1])b.box('light',other+k*.575,machine-s*.425,f+1.1,.031,1.41,.025,0xe6fdff)
    for(let row=0;row<4;row++){
      const h=f+.53+row*.326
      b.box('steel',other,machine-s*.425,h,.052,.037,1.14,frame)
      for(let j=0;j<7;j++)b.box('paint',other+(j-3)*.148,machine-s*.43,h+.124,.044,.184,.109,j%2===0?0x9a4c32:0x5d9378)
    }
  }
  b.box('base',d,machine,f+.95,.8,1.9,.72,0x8c7962)
  b.box('paint',d,machine-s*.406,f+.95,.021,1.84,.68,0xbd822c)
  b.box('rubber',d,machine-s*.422,f+1.249,.016,.445,.61,sash)
  b.box('steel',d,machine-s*.433,f+.78,.032,.197,.362,0x434444)
  for(let i=0;i<6;i++)b.box('light',d+dir*(-.22+.088*i),machine-s*.434,f+1.286,.015,.051,.046,0xc0de98)
}

// Static enclosures. The door faces the nearest stair landing.
function lift(b:Batch,d:number,x:number,f:number,o:number){
  for(const side of [-1,1]){
    b.box('glass',d,x+side*1.04,f+1.42,.036,2.84,2.37,0x52b2a3)
    b.box('steel',d,x+side*1.04,f+.215,.092,.43,2.39,0xbebfbe)
    for(const k of [-1,1])b.box('steel',d+k*1.18,x+side*1.04,f+1.42,.094,2.84,.095,0xa0a39c)
    b.box('base',d-o*1.18,x+side*.31,f+1.09,.61,2.18,.1,0x777c77)
    b.box('steel',d-o*1.18,x+side*.83,f+1.09,.417,2.18,.127,0xbabeba)
  }
  b.box('glass',d+o*1.18,x,f+1.42,2.07,2.84,.045,0x389677)
  b.box('steel',d-o*1.18,x,f+2.44,2.1,.52,.122,0xb2b6af)
  b.box('light',d-o*1.248,x,f+2.42,.36,.14,.027,0x4c735d)
  b.box('steel',d,x,f+2.799,2.21,.202,2.54,0x989d98)
  b.box('paint',d,x,f+3.215,2.15,.64,2.43,0x427866)
  for(const k of [-1,1]){
    b.box('rubber',d+k*1.222,x,f+3.218,1.32,.448,.022,0x2c3937)
    for(let j=0;j<6;j++)b.box('steel',d+k*1.241,x,f+3.024+j*.074,1.27,.039,.035,0x96a29d)
  }
  b.box('bumps',d-o*1.625,x,f+.014,1.32,.026,.324,0xffffff)
}

// The two Line 9 transfer vestibules open directly off the platform.
// The upper landing opens into the covered passage back south.
function hall(b:Batch,labels:Signs,d:number,wall:number,s:number,f:number,pitch:number,inner:boolean){
  const dir=b.course.dir
  const x=(u:number)=>wall+s*u
  const w=2*pitch
  passage(b,d-dir*pitch,wall,s,f)
  b.box('base',d,x(3.83),f-.107,7.66,.214,w,0xc3c1bb)
  b.box('cement',d,x(3.83),f-.395,7.66,.372,w,0x9b9d9d)
  b.box('glass',d,x(3.83),f+2.885,7.66,.072,w,0xbad4d2)
  b.box('glass',d,x(7.602),f+1.405,.043,2.8,w,0x99bfc1)
  b.box('steel',d,x(7.62),f+.177,.077,.354,w,0x767c7c)
  b.pipe('steel',d-pitch,d+pitch,x(7.315),f+.94,.035,frame)
  for(let j=0;j<=10;j++){
    const at=d-pitch+j*w/10
    b.box('steel',at,x(7.602),f+1.484,.108,2.985,.077,frame)
    b.box('steel',at,x(7.315),f+.47,.042,.94,.039,frame)
    b.box('steel',at,x(3.83),f+2.796,7.66,.161,.19,frame)
    b.box('steel',at,x(7.59),f+1.208,.078,.554,.057,sash)
  }
  for(let j=0;j<10;j++){
    const at=d-pitch+(j+.5)*w/10
    for(const h of [.96,1.47])b.box('base',at,x(7.564),f+h,.062,.051,w/10,sash)
  }
  for(let j=0;j<10;j++){
    b.box('base',d,x(.22+j*.796),f+2.738,.048,.094,w,frame)
  }
  for(const k of [-1,1]){
    b.box('glass',d+k*pitch,x(1.58),f+1.41,3.17,2.82,.035,0xacc4c5)
    b.box('steel',d+k*pitch,x(1.58),f+.127,3.17,.254,.061,0x727778)
    b.pole('steel',d+k*pitch*.86,x(.35),f+1.377,.174,2.75,0xa9a9a8)
    b.box('light',d+k*pitch*.55,x(3.87),f+2.67,6.91,.075,.088,0xebeae0)
  }
  b.box('glass',d+dir*pitch,x(5.42),f+1.41,4.48,2.82,.035,0xacc4c5)
  b.box('steel',d+dir*pitch,x(5.42),f+.127,4.48,.254,.061,0x727778)
  b.box('steel',d,x(.13),f+2.642,.27,.294,w,0xb0b3b2)
  const sign=d-dir*2.25
  b.box('rubber',sign,x(.036),f+2.445,.127,.383,2.65,0x363c3b)
  if(labels.dangsanTransfer)b.face(labels.dangsanTransfer,sign,x(-.041),f+2.445,2.6,.34,-s*HALF)
  const kiosk=d+dir*2.75
  b.box('base',kiosk,x(.729),f+1.28,1.534,2.56,3.32,0xa6a69f)
  // The shop counter returns around the corner towards the passage.
  const corner=kiosk-dir*1.682
  b.box('paint',corner,x(.729),f+2.335,1.534,.3,.053,0x284451)
  b.box('light',corner,x(.729),f+2.215,1.534,.033,.061,0x6ac3ce)
  b.box('rubber',corner,x(.729),f+1.051,1.38,1.94,.057,0x2c3435)
  for(let j=0;j<4;j++){
    b.box('steel',corner-dir*.058,x(.729),f+.215+j*.44,1.29,.041,.151,frame)
    for(let k=0;k<6;k++){
      const q=x(.212+k*.205)
      const h=f+.352+j*.44
      b.pole('paint',corner-dir*.057,q,h,.069,.224,(j+k)%2===0?0x6a9681:0xb08866)
      b.pole('base',corner-dir*.057,q,h+.127,.037,.03,0xe4dfc2)
    }
  }
  b.box('glass',corner-dir*.146,x(.729),f+1.051,1.33,1.906,.022,0xbad3d9)
  b.box('paint',kiosk,x(-.042),f+2.335,.05,.3,3.33,0x284451)
  b.box('light',kiosk,x(-.075),f+2.215,.027,.033,3.33,0x6ac3ce)
  b.box('glass',kiosk,x(-.066),f+1.068,.038,2.07,3.17,0x86a7aa)
  for(const k of [-1,1]){
    b.box('steel',kiosk+k*1.59,x(-.096),f+1.071,.079,2.12,.081,0x9a9c96)
  }
  if(!inner){
    for(let j=0;j<22;j++)b.box('steel',kiosk,x(-.091),f+.065+j*.095,.03,.08,3.12,0xb9b8b3)
  }
  if(inner){
    for(let j=0;j<4;j++){
      b.box('base',kiosk,x(-.143),f+.248+j*.408,.241,.073,2.74,0x74797d)
      for(let k=0;k<9;k++)b.box('paint',kiosk+(k-4)*.281,x(-.158),f+.382+j*.408,.165,.179,.226,j%2===0?0x9a4c32:0x5d9378)
    }
    b.box('paint',sign,x(-1.805),f+.009,3.61,.009,.109,0x399964)
    b.box('paint',sign-dir*23,x(-3.66),f+.009,.135,.009,46,0x399964)
    b.box('paint',sign-dir*3.1,x(-3.13),f+.009,.134,.009,6.1,0x399964)
  }
}

// From the transfer sign turn towards Yeongdeungpo-gu Office.
// Both sides use a glazed passage with a covered, descending bank.
// The model ends at the first escalator enclosure.
function passage(b:Batch,d:number,wall:number,s:number,f:number){
  const dir=b.course.dir
  const x=(u:number)=>wall+s*u
  const centre=x(5.42)
  b.box('cement',d-dir*4.25,centre,f-.362,4.48,.724,8.5,0xa8aaa5)
  b.box('glass',d-dir*4.25,centre,f+2.896,4.48,.067,8.5,0xd1d3cc)
  for(const k of [-1,1]){
    const side=centre+s*k*2.169
    b.box('glass',d-dir*4.25,side,f+1.44,.031,2.88,8.5,0xbdced0)
    b.box('steel',d-dir*4.25,side,f+.363,.11,.726,8.5,0x697173)
    for(let j=0;j<8;j++)b.box('base',d-dir*4.25,side-s*k*.06,f+.065+j*.085,.052,.026,8.5,0x4f5554)
    b.pipe('steel',d-dir*4.25-4.25,d-dir*4.25+4.25,side-s*k*.171,f+.895,.035,frame)
    b.box('light',d-dir*4.25,centre+s*k*.845,f+2.684,.071,.056,8.5,0xe7e8e2)
  }
  for(let j=0;j<=10;j++){
    const at=d-dir*j*.85
    b.box('steel',at,centre,f+2.809,4.48,.144,.19,frame)
    for(const k of [-1,1]){
      b.box('steel',at,centre+s*k*2.169,f+1.44,.133,2.88,.13,frame)
      b.box('steel',at,centre+s*k*2.016,f+.447,.044,.894,.038,frame)
    }
  }
  const start=d-dir*8.5
  b.box('bumps',start+dir*.49,centre,f+.012,3.97,.021,.39,0xffffff)
  b.box('steel',start,centre,f+2.526,4.45,.492,.281,0x818681)
  for(let j=0;j<20;j++){
    const at=start-dir*(.195+j*.39)
    const y=f-j*.216
    b.box('cement',at,centre,y-.518,4.48,.644,.391,0x959696)
    b.box('rubber',at,centre,y-.23,4.16,.28,.39,0x31373b)
    b.box('steel',at,centre,y-.134,4.16,.084,.383,0x757a7c)
    b.box('paint',at+dir*.168,centre,y-.087,4.16,.014,.043,0xe2ad3f)
    for(const k of [-1,1]){
      b.box('glass',at,centre+s*k*2.17,y+1.353,.036,3.106,.39,0xbcd2d2)
      b.box('steel',at,centre+s*k*2.17,y+1.353,.114,3.106,.064,frame)
    }

    b.box('steel',at+dir*.177,centre,y+2.93,4.51,.261,.081,frame)
  }
  const slope=dir*.50578
  b.box('glass',start-dir*3.9,centre,f+.822,4.48,.073,8.917,0xacbebe,0,slope,0)
  for(const k of [-3,-1,1,3]){
    const side=centre+s*k*.688
    b.box('steel',start-dir*3.9,side,f-1.84,.113,.964,8.917,0x90948f,0,slope,0)
    b.box('rubber',start-dir*3.9,side,f-1.38,.087,.107,8.917,0x2d3130,0,slope,0)
    b.box('steel',start+dir*.288,side,f+.327,.141,.802,.61,0x919693)
    b.box('rubber',start+dir*.288,side,f+.756,.11,.081,.61,0x272c28)
  }
  b.box('base',start-dir*7.82,centre,f-2.957,4.48,3.48,.117,0x23262b)
}

// Door panels follow the spaces between pairs of PSD openings. The
// published A/B panel dimensions are outer frame sizes, not image sizes.
export function dangsanDoors(b:Batch,st:Platform,labels:Signs,positions:number[],edge:number,s:number,f:number,width:number){
  const x=edge+s*.36,dir=b.course.dir
  const bays=s*dir<0?[-60,-50,-40,-30,20,30,40]:[-60,-50,-40,-30,-20,-10,40]
  for(let i=1;i<positions.length;i++){
    const a=positions[i-1],z=positions[i],d=(a+z)/2
    const t=Math.round((d-st.d)*dir)
    const index=bays.indexOf(t)
    if(index<0)continue
    const span=Math.min(z-a-width-.18,t%20===0?3.336:2.537)
    if(span<2)continue
    b.box('base',d,x,f+1.24,.107,1.472,span,0x686d6e)
    b.face(labels.ads[index%4],d,x+s*.059,f+1.24,span-.078,1.39,s*HALF)
    for(const k of [-1,1])b.box('steel',d+span*.392*k,x,f+.258,.072,.516,.06,0x6a7275)
  }
}
