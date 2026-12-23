import {glazed,joints,pale,white,type Labels,type Site} from './house-parts.ts'

// Station buildings that face a square or a wide road: Byeollae, Toegyewon,
// Pyeongnae-Hopyeong and Cheongpyeong on the Gyeongchun Line, and Yangjeong,
// Wondeok, Digital Media City and Korea Aerospace University on the
// Gyeongui-Jungang Line. Fronts follow the photographs in
// docs/seoul-station-survey.md. Widths and heights are read off doors, so
// they are estimates, as are the depths and the ends.

const blue=0x2357a5,dark=0x24303a
type Point=[number,number,number]
/** Part of an upright drum, its angles running from the square towards +u. */
export function drum(s:Site,cu:number,cv:number,r:number,from:number,to:number,lo:number,hi:number,n:number,color:(k:number)=>number,w=r){
  const p=(k:number,q:number,y:number):Point=>{
    const t=from+(to-from)*k/n
    return [cu+q*Math.sin(t),cv+q*Math.cos(t),y]
  }
  for(let k=0;k<n;k++)s.quad(color(k),p(k,r,lo),p(k+1,r,lo),p(k+1,w,hi),p(k,w,hi))
}
export function doors(s:Site,u:number,v:number,along:number,high:number,leaves:number){
  s.box('rubber',u,v,high/2,along,.1,high,dark)
  for(let i=0;i<=leaves;i++)s.box('steel',u-along/2+along*i/leaves,v+.1,high/2,.09,.1,high,0xb9c0c2)
  s.box('steel',u,v+.1,2.2,along,.09,.08,0xb9c0c2)
}

/** Byeollae: a long hall whose turquoise roof folds down to the road. */
export function byeollae(s:Site,labels:Labels){
  const half=62,teal=0x74b9b1,panel=0xcfd2d1,front=7
  s.box('base',0,-1,5.4,2*half,15,12,panel)
  joints(s,0,front-.48,2*half,3.7,7.8,1.3)
  s.box('paint',0,front-.46,1.7,2*half-2,.1,3.4,0x35536b)
  for(let u=-half+2;u<half;u+=2.2)s.box('steel',u,front-.38,1.7,.08,.1,3.4,0x9fb0b8)
  // Clerestory under the eaves, then the leaning roof.
  s.box('paint',0,front-.46,9.5,2*half-1,.1,2.9,0x3b464b)
  for(let u=-half+1;u<half;u+=1.9)s.box('steel',u,front-.36,9.5,.16,.14,2.9,0xbfc3c2)
  s.quad(teal,[-half,front+.5,11],[half,front+.5,11],[half,-6,14.2],[-half,-6,14.2])
  s.quad(0x5f9d96,[-half,-8.4,11],[half,-8.4,11],[half,-6,14.2],[-half,-6,14.2])
  s.box('paint',0,front+.4,11,2*half,.3,.35,0xd9dddc)
  for(let u=-half;u<=half;u+=3.1)s.rod([u,front+.5,11.05],[u,-6,14.25],.04,0x5fa39b)
  // Slanting folds of the roof between the window bays.
  for(const [u,w] of [[26,13],[52,9]] as const)
    s.quad(teal,[u+3,front+.2,0],[u+8,front+.2,0],[u+w,front+.6,11],[u-3,front+.6,11])
  // The white slab that carries the name leans across the bays.
  const lean=(y:number)=>-15-1.35*(11.6-y),out=(y:number)=>front+2.6-.12*y
  s.quad(0xe2ebea,[lean(0),out(0),0],[-half-1,out(0),0],[-half-1,out(8),8],[lean(8),out(8),8])
  s.quad(0xe4dcb4,[lean(8),out(8),8],[-half-1,out(8),8],[-half-1,out(12.6),12.6],[lean(12.6),out(12.6),12.6])
  s.quad(0xb4bbba,[lean(0),out(0),0],[lean(12.6),out(12.6),12.6],[lean(12.6),front-.5,12.6],[lean(0),front-.5,0])
  s.quad(teal,[lean(12.6),out(12.6),12.6],[-half-1,out(12.6),12.6],[-half-1,-6,14.2],[lean(12.6),-6,14.2])
  for(let u=-34;u>-half;u-=1.5)s.rod([u,out(0)+.03,0],[u,out(8)+.03,8],.025,0xbcc9c8)
  // Folded porch on slanting posts.
  s.quad(0xe7e8e5,[-9,front,4.4],[10,front,5.2],[12,front+7,6.1],[-11,front+7,5])
  s.quad(0xb9bbb8,[-9,front,4.1],[10,front,4.9],[12,front+7,5.7],[-11,front+7,4.6])
  s.quad(0xf0f1ee,[-11,front+7,4.6],[12,front+7,5.7],[12,front+7,6.1],[-11,front+7,5])
  for(const u of [-7,-6,8,9])s.rod([u*.9,front+5,-.4],[u,front+6,5],.13,0xdfe2e1)
  s.box('paint',0,front+1.4,3.75,11,.16,.6,blue)
  doors(s,0,front-.3,13,3.3,8)
  // Covered escalator down from the walkway over the road.
  const grey=0x8a8c8d
  s.box('base',31,front+4.6,7.6,8,4,5,grey)
  s.box('base',33,front+4.6,2.4,1.2,1.2,5.6,grey)
  for(const v of [front+2.6,front+6.6]){
    s.quad(grey,[27,v,5.1],[27,v,10.1],[13,v,3.2],[13,v,-.4])
    s.quad(0x6f8b8b,[26.4,v+.03,7.3],[26.4,v+.03,9],[14,v+.03,2.9],[14,v+.03,1.4])
  }
  s.quad(0x9a9c9d,[27,front+2.6,10.1],[27,front+6.6,10.1],[13,front+6.6,3.2],[13,front+2.6,3.2])
  if(labels.exterior)s.sign(labels.exterior,-34,out(10.3)+.2,10.3,20,4)
}

/** Toegyewon: a deep canopy on flared columns under a second, wider roof. */
export function toegyewon(s:Site,labels:Labels){
  const front=5.5,cream=0xddd8cc
  s.box('base',0,-.4,3.6,86,11.6,8.4,cream)
  joints(s,0,front-.08,86,.4,7.6,1)
  s.box('paint',0,front-.06,6.1,86,.08,.24,0xc9c489)
  // Upper floor behind green lattice, and the long thin roof.
  s.box('paint',0,-1.4,9.4,84,8.6,3.4,0x47514d)
  for(let u=-41;u<41;u+=4.1)for(const k of [0,1])
    s.rod([u+4.1*k,front-2.4,7.9],[u+4.1*(1-k),front-1.6,11],.09,0x8fa58c)
  s.box('base',0,0,11.3,46,18,.5,0xeceae4)
  s.rod([-23,9,11.3],[23,9,11.3],.28,0xf0eee8)
  for(const o of [-1,1])s.box('base',o*32.5,-1,11,19,13,.35,0x9fb39d)
  for(const u of [-17,17])s.rod([u,2,11.5],[u,2,14.4],.35,0xa3aa9c)
  // Canopy over the square.
  s.box('base',0,front+5.6,7.1,38,11.4,1.1,0xe9e6df)
  s.box('base',0,front+5.6,6.5,37,10.8,.14,0xc9c6c0)
  for(const u of [-11.5,11.5]){
    s.rod([u,front+7,-.5],[u,front+7,5],.62,0xbdb5a8)
    drum(s,u,front+7,.64,-Math.PI,Math.PI,4.6,6.4,14,()=>0xb1aa9e,2.2)
  }
  for(const u of [-14,-8.4,-2.8,2.8,8.4,14])s.rod([u,front+.5,-.5],[u,front+.5,6.4],.78,0xcdc6b8)
  for(const u of [-11.2,-5.6,0,5.6,11.2])doors(s,u,front+.1,3.8,3.4,2)
  s.box('paint',0,front+.9,3.9,7,.16,.55,blue)
  for(let u=-15;u<16;u+=5)for(const v of [front+3,front+7.5])s.box('light',u,v,6.4,.34,.34,.05,0xf4f1e6)
  // Slatted frame for the name, over the upper roof.
  for(let i=0;i<10;i++)s.box('steel',0,7.4,11.9+.34*i,12.6,.05,.09,0xc4c7c6)
  for(const u of [-6,-2,2,6])s.rod([u,7.3,11.5],[u,7.3,15],.06,0xa5a9a9)
  // Lamp columns lining the approach.
  for(let i=0;i<4;i++)for(const o of [-1,1]){
    s.box('steel',o*8.5,front+15+5*i,1.7,.42,.42,4,0x8c8f92)
    s.box('light',o*8.5,front+15.22+5*i,2,.24,.03,2.4,0xe9ecee)
  }
  s.box('base',0,7.4,14.4,9.2,.12,3.5,0xc2cad3)
  if(labels.exterior)s.sign(labels.exterior,0,7.6,14.4,18,3.6)
}

/** Pyeongnae-Hopyeong: a blank white block over broad steps. */
export function pyeongnae(s:Site,labels:Labels){
  const front=7,floor=1.95
  for(const o of [-1,1]){
    s.box('base',o*36,-1,5.9,46,14,13,0xdcdeda)
    joints(s,o*36,front-.98,46,.2,9,1.1)
    s.box('paint',o*36,front-.96,10.3,45,.08,1.9,0x5b6a70)
    for(let i=0;i<=20;i++)s.box('steel',o*36-22.5+2.25*i,front-.88,10.3,.1,.1,1.9,0xd5d9d8)
    s.box('base',o*36,-1,12.5,46.6,14.8,.5,0xeceeeb)
  }
  s.box('base',0,0,7.2,26,2*front,15.6,0xeff0ec)
  joints(s,0,front+.02,26,5.4,14.6,.8)
  for(let u=-12;u<=12;u+=1.6)s.box('base',u,front+.02,10,.03,.03,9.2,0xc4c8c7)
  s.box('base',0,0,15.15,26.6,14.6,.3,0xd9dcda)
  // Entrance at the head of the steps.
  s.box('rubber',0,front+.04,floor+2,15,.1,4,0x3a4146)
  for(const u of [-5,0,5])s.box('steel',u,front+.16,floor+1.6,.12,.12,3.2,0xc3c9ca)
  for(let i=0;i<=10;i++)s.box('steel',-7.4+1.48*i,front+.14,floor+1.5,.06,.08,3,0x99a2a6)
  s.box('paint',0,front+1.1,floor+3.3,15.6,2,.72,blue)
  s.box('paint',0,front+.3,floor+2.4,5.6,.12,.44,blue)
  s.box('base',0,front+1.8,floor/2-.3,25,3.6,floor+.6,0xbfb8a9)
  for(let i=0;i<12;i++)s.box('base',0,front+3.75+.34*i,(floor-.16*i)/2-.4,21,.36,floor-.16*i+.8,i%2?0xb9b1a2:0xc9c2b4)
  for(const o of [-1,1]){
    s.quad(0xe1ddd2,[o*10.7,front+3.6,floor+.9],[o*10.7,front+7.8,.75],[o*10.7,front+7.8,-.5],[o*10.7,front+3.6,-.5])
    s.rod([o*10.7,front+3.6,floor+.9],[o*10.7,front+7.8,.75],.22,0xeae6db)
    s.box('base',o*15.5,front+9.4,.42,4,.5,.12,0x7a5b43)
    for(const k of [-1.4,1.4])s.box('base',o*15.5+k,front+9.4,.1,.3,.45,.6,0x9b9a96)
  }
  // Flower tubs down the middle of the square.
  for(let i=0;i<4;i++){
    drum(s,0,front+10.5+2.6*i,.5,-Math.PI,Math.PI,-.1,.62,10,()=>0x8b6a4d,.85)
    s.box('base',0,front+10.5+2.6*i,.72,1.2,1.2,.36,i%2?0xd6a72c:0xc4573a)
  }
  s.box('base',0,front-1,16.5,5.6,.5,2.3,0x9aa9b4)
  if(labels.exterior)s.sign(labels.exterior,0,front-.72,16.55,9.4,1.88)
}

/** Cheongpyeong: a panelled drum with a balcony cut into it. */
export function cheongpyeong(s:Site,labels:Labels){
  const r=12,top=10.2,n=30,a=-Math.PI*.58,z=Math.PI*.58,wall=0xdde1e4
  // Seen from the square, +u lies to the left.
  const step=(z-a)/n,at=(k:number)=>a+step*(k+.5)
  const balcony=(k:number)=>at(k)>-.05&&at(k)<.62,glass=(k:number)=>at(k)>-1.02&&at(k)<-.58
  drum(s,0,0,r,a,z,3.6,5.2,n,k=>glass(k)?0x5f858b:wall)
  drum(s,0,0,r,a,z,7.7,top,n,k=>glass(k)&&at(k)<-.7?0x5f858b:wall)
  drum(s,0,0,r-.02,a,z,-.6,3.6,n,k=>glass(k)?0x5f858b:at(k)>-.32&&at(k)<.75?0x3a464b:wall)
  for(let k=0;k<n;k++){
    const t=a+step*k,w=t+step,p=(q:number,x:number,y:number):Point=>[q*Math.sin(x),q*Math.cos(x),y]
    s.quad(balcony(k)?0x4b5459:glass(k)?0x5f858b:wall,...[p(balcony(k)?r-2:r,t,5.2),p(balcony(k)?r-2:r,w,5.2),p(balcony(k)?r-2:r,w,7.7),p(balcony(k)?r-2:r,t,7.7)])
    if(balcony(k)){
      s.quad(0xc7cbcd,p(r-2,t,5.2),p(r-2,w,5.2),p(r,w,5.2),p(r,t,5.2))
      s.quad(0x9da2a5,p(r-2,t,7.7),p(r-2,w,7.7),p(r,w,7.7),p(r,t,7.7))
      for(const y of [5.65,6.05,6.3])s.rod(p(r-.05,t,y),p(r-.05,w,y),.03,0xe4e8e9)
    }
    s.quad(0x9ea3a4,[0,0,top],[0,0,top],p(r,w,top),p(r,t,top))
    s.rod(p(r+.02,t,top+.06),p(r+.02,w,top+.06),.12,0xc9ced1)
    for(const y of [1.1,2.3,4.4,8.9])if(!glass(k)&&!(y<3&&at(k)>-.32&&at(k)<.75))
      s.rod(p(r+.01,t,y),p(r+.01,w,y),.018,0xa9b0b4)
    if(k%2===0&&!balcony(k))s.rod(p(r+.01,t,3.7),p(r+.01,t,top),.018,0xa9b0b4)
    if(at(k)>-.12&&at(k)<.72)s.quad(blue,p(r+.14,t,3.7),p(r+.14,w,3.7),p(r+.14,w,4.4),p(r+.14,t,4.4))
  }
  // Two-storey wings, with the grey barrel of the platform hall behind.
  for(const o of [-1,1]){
    s.box('base',o*25,-3,3,28,12,7.2,0xe0e2e3)
    joints(s,o*25,3.02,28,.2,6.3,1.2)
    for(let i=0;i<7;i++)s.box('paint',o*(14.5+3.4*i),3.04,4.6,1.7,.08,1.2,0x4c6168)
    for(let k=0;k<8;k++){
      const f=(j:number):[number,number]=>{const t=Math.PI*j/8;return [-3.6+4.4*Math.cos(t),6.6+3.4*Math.sin(t)]}
      const [v,y]=f(k),[w,h]=f(k+1)
      s.quad(k%2?0x9da3a7:0xa8aeb1,[o*11,v,y],[o*39,v,y],[o*39,w,h],[o*11,w,h])
    }
  }
  s.box('base',0,-5,4.6,20,8,10.4,0xd4d8da)
  // Letters stand on a light frame along the rim.
  for(const u of [-3.4,-1.2,1,3.2])s.rod([u,9.6,top],[u,9.6,top+2.6],.05,0xb5babd)
  // Farm shop beside the entrance.
  s.box('base',-20,8,1.5,6.4,3.4,3.6,0x9b9ea0)
  s.box('base',-20,8.1,3.5,6.8,3.9,.5,0xd9d9d5)
  s.quad(0xb9bdbd,[-23,9.7,2.9],[-17,9.7,2.9],[-17,11.2,2.4],[-23,11.2,2.4])
  s.box('paint',-20,9.74,1.5,5.4,.08,1.6,0x3c6670)
  if(labels.exterior)s.sign(labels.exterior,0,9.72,top+2,17,3.4)
}

/** Yangjeong: a tiled wall with a mint glass wedge above a round arch. */
export function yangjeong(s:Site,labels:Labels){
  const half=52,front=6,tile=0xd9d2c4,mint=0x9cc9bd
  s.box('base',0,-1,4.6,2*half,13.9,11.2,tile)
  joints(s,0,front-.03,2*half,.3,7.6,.95)
  for(let u=-half+1.9;u<half;u+=1.9)s.box('base',u,front-.03,4,.03,.03,7.4,0xb8b1a4)
  s.box('paint',0,front-.02,8.6,2*half,.08,1.3,0x79999a)
  for(let u=-half;u<=half;u+=1.6)s.box('steel',u,front+.05,8.6,.08,.08,1.3,0xcfd4d1)
  s.box('base',0,-.9,9.75,2*half+.4,14.4,.95,0xc9a987)
  // The wedge narrows towards the entrance.
  const wide=(y:number)=>7.4+1.75*(y-3.6)
  s.quad(mint,[-wide(3.6),front+.08,3.6],[wide(3.6),front+.08,3.6],[wide(8.1),front+.08,8.1],[-wide(8.1),front+.08,8.1])
  for(let y=4.2;y<8.2;y+=.78)s.box('steel',0,front+.13,y,2*wide(y),.07,.09,0x8d9a92)
  for(let u=-14;u<=14;u+=1.15){
    const lo=Math.max(3.6,3.6+(Math.abs(u)-7.4)/1.75)
    if(lo<8)s.box('steel',u,front+.13,(lo+8.1)/2,.09,.07,8.1-lo,0x8d9a92)
  }
  const n=20,ring=(k:number,q:number,v:number):Point=>{
    const t=Math.PI*k/n
    return [q*Math.cos(t),v,2.7+.62*q*Math.sin(t)]
  }
  for(let k=0;k<n;k++){
    s.quad(0xe6e1d6,ring(k,5.9,front+1.7),ring(k+1,5.9,front+1.7),ring(k+1,7.5,front+1.7),ring(k,7.5,front+1.7))
    s.quad(0xd3cdc0,ring(k,7.5,front+1.7),ring(k+1,7.5,front+1.7),ring(k+1,7.5,front),ring(k,7.5,front))
    s.quad(0xb7b1a5,ring(k,5.9,front+1.7),ring(k+1,5.9,front+1.7),ring(k+1,5.9,front+.2),ring(k,5.9,front+.2))
    s.quad(0xcfc8ba,[0,front+.2,2.7],[0,front+.2,2.7],ring(k+1,5.9,front+.2),ring(k,5.9,front+.2))
  }
  doors(s,0,front+.2,12,2.9,8)
  for(const u of [-6.9,0,6.9])s.rod([u,front+1.3,-.5],[u,front+1.3,u?2.8:5.4],.55,0xe0dacd)
  s.box('paint',0,front+1.95,3.05,15.4,.14,.62,0x3f78b4)
  for(let i=0;i<2;i++)s.box('base',0,front+2.6+.4*i,.1-.16*i,17,.9,.3,0xb8b4ab)
  // Clipped conifers either side of the steps.
  for(const o of [-1,1])for(let i=0;i<3;i++)
    drum(s,o*(10+2.6*i),front+1.5,1.15,-Math.PI,Math.PI,-.2,3+.4*(i%2),9,k=>k%2?0x35542f:0x3e6037,.12)
  s.box('paint',0,front-.6,11.3,5.4,.5,2,0x2f7f6d)
  if(labels.exterior)s.sign(labels.exterior,0,front-.3,11.35,8.6,1.72)
}

/** Wondeok: low white wings beside a glazed hall under a folded roof. */
export function wondeok(s:Site,labels:Labels){
  const front=6,post=0x7f9aa6
  for(const [u,along] of [[-18,24],[17.5,17]] as const){
    s.box('base',u,-1.4,2.2,along,13.2,5.6,0xe4e5e3)
    joints(s,u,front-.78,along,.3,4.8,.9)
    s.box('base',u,-1.4,5.1,along+.5,13.8,.3,0xb9bcba)
    const m=Math.round(along/4.4)
    for(let i=0;i<m;i++)s.box('paint',u-along/2+along*(i+.5)/m,front-.76,2,1.5,.08,1.5,0x4e646e)
  }
  s.box('base',0,-1.6,3.2,14,12.4,7.6,0xdadddc)
  glazed(s,-1,front-.9,15,.1,6.6,1.5,0x4e7f98)
  doors(s,-1,front-.7,7,2.6,4)
  s.box('paint',-1,front-.55,3.05,7.6,.12,.55,blue)
  // Butterfly roof over the entrance, on forked posts.
  const roof=(o:number,y:number)=>{
    s.quad(0xd7dada,[4+o,front-6,7.3+y],[-12,front-6,8.5+y],[-12,front+6.4,8.5+y],[4+o,front+6.4,7.3+y])
  }
  roof(0,0);roof(0,.34)
  s.quad(0xeceeed,[4,front+6.4,7.3],[-12,front+6.4,8.5],[-12,front+6.4,8.84],[4,front+6.4,7.64])
  for(const u of [-10.5,1.8])for(const v of [front+.8,front+5]){
    const y=7.3+(4-u)*.075
    s.rod([u,v,-.5],[u,v,y-2.2],.2,post)
    for(const o of [-1,1])s.rod([u,v,y-2.2],[u+o*1.5,v,y-.05],.13,post)
  }
  s.quad(0x5aa6cc,[-8.5,front-.6,3.7],[6.5,front-.6,3.7],[6.5,front+2.4,4.3],[-8.5,front+2.4,4.3])
  for(let i=0;i<9;i++)s.box('steel',-17,front-3,5.6+.32*i,9,.05,.08,0xc4c8c9)
  for(const u of [-21,-18.3,-15.7,-13])s.rod([u,front-3.1,5.2],[u,front-3.1,8.4],.05,0xa5abad)
  if(labels.exterior)s.sign(labels.exterior,-17,front-2.94,7.1,8.4,1.68)
}

/** Digital Media City: stepped stone wings about an arched glass bay. */
export function mediaCity(s:Site,labels:Labels){
  const front=12,back=-12,stone=0xb9b2a4,glass=0x35505a,deep=front-back
  for(const [w,h,set] of [[21,9.4,1.5],[15,12,1],[9.6,14.6,.5],[6.3,16.4,0]] as const){
    s.box('base',0,-set/2,h/2-.4,2*w,deep-set,h+.8,stone)
    joints(s,0,front-set+.02,2*w,.3,h,.82)
    s.box('base',0,-set/2,h+.1,2*w+.3,deep-set+.3,.24,0xcac4b7)
  }
  // Panes follow the steps of the parapet.
  for(const o of [-1,1]){
    for(const [u,along,lo,hi,v] of [[7.9,2.4,4.6,12.4,front-.45],[12.3,5,4.6,10,front-.95],[18,4.6,4.6,7.6,front-1.45]] as const){
      s.box('paint',o*u,v,(lo+hi)/2,along,.12,hi-lo,glass)
      const n=Math.round(along/1.2),m=Math.round((hi-lo)/1)
      for(let i=0;i<=n;i++)s.box('steel',o*u-along/2+along*i/n,v+.08,(lo+hi)/2,.06,.08,hi-lo,0x7e8f94)
      for(let i=0;i<=m;i++)s.box('steel',o*u,v+.08,lo+(hi-lo)*i/m,along,.08,.06,0x7e8f94)
    }
    s.box('paint',o*4.9,front+.04,6.6,1.15,.1,10.6,glass)
    for(let y=1.6;y<12;y+=1)s.box('steel',o*4.9,front+.1,y,1.15,.06,.06,0x7e8f94)
    for(let k=0;k<10;k++){
      const p=(j:number):Point=>[o*4.9+.55*Math.cos(Math.PI*j/5),front+.07,14.6+.55*Math.sin(Math.PI*j/5)]
      s.quad(0xe6e4de,[o*4.9,front+.07,14.6],[o*4.9,front+.07,14.6],p(k),p(k+1))
    }
  }
  s.box('base',0,front+.3,7.6,7.4,.8,16.4,0xaaa395)
  s.box('paint',0,front+.74,8.4,5.6,.1,14,glass)
  for(let i=0;i<=5;i++)s.box('steel',-2.8+1.12*i,front+.82,8.4,.07,.08,14,0x7e8f94)
  for(let y=2;y<15.4;y+=.96)s.box('steel',0,front+.82,y,5.6,.08,.06,0x7e8f94)
  // Round head with its wheel of glazing bars and the rim for the letters.
  const n=16,arc=(k:number,q:number,v:number):Point=>[q*Math.cos(Math.PI*k/n),v,15.4+q*Math.sin(Math.PI*k/n)]
  for(let k=0;k<n;k++){
    s.quad(glass,[0,front+.76,15.4],[0,front+.76,15.4],arc(k,2.8,front+.76),arc(k+1,2.8,front+.76))
    s.quad(0x8a9396,arc(k,2.8,front+.9),arc(k+1,2.8,front+.9),arc(k+1,4,front+.9),arc(k,4,front+.9))
    s.quad(0x9da5a7,arc(k,4,front+.9),arc(k+1,4,front+.9),arc(k+1,4,front-1.4),arc(k,4,front-1.4))
    s.quad(0x838b8e,[0,front-1.4,15.4],[0,front-1.4,15.4],arc(k,4,front-1.4),arc(k+1,4,front-1.4))
    if(k%2===0)s.rod([0,front+.82,15.4],arc(k,2.8,front+.82),.04,0xc6ccce)
    s.rod(arc(k,1.4,front+.82),arc(k+1,1.4,front+.82),.04,0xc6ccce)
  }
  // Porch with a dark fascia.
  s.box('paint',0,front+2.2,3.7,12.4,4,.9,0x4d5356)
  s.box('paint',0,front+4.24,3.7,8.8,.1,.62,blue)
  for(const o of [-1,1])s.box('base',o*5.8,front+2.2,1.4,.6,3.4,3.8,stone)
  doors(s,0,front+.95,9.6,3.1,6)
  s.box('base',0,front+3,-.1,14,5.6,.4,0xc3bfb5)
  s.box('paint',19,front-1.2,1.2,2.6,.1,2.4,0xe7e6df)
  if(labels.exterior)s.sign(labels.exterior,0,front+1,17.6,7.4,1.48)
}

/** Korea Aerospace University: orange bands around a bowed glass front. */
export function aerospace(s:Site,labels:Labels){
  const front=9,half=24.5,panel=0xc9cac8,orange=0xc98536
  s.box('base',0,-1,3.9,2*half,2*front-2,9.2,panel)
  joints(s,0,front-1.98,2*half,.4,8.3,1.05)
  s.box('base',0,-1,8.6,2*half+.3,2*front-1.7,.26,0xdadbd8)
  const v=front-1.96
  for(const u of [-20.5,-16.5,14,18.5,22])for(const [y,h] of [[1.7,1.9],[5.9,1.5]] as const){
    s.box('paint',u,v,y,2.5,.08,h,0x4d6872)
    for(const k of [-1.25,0,1.25])s.box('steel',u+k,v+.07,y,.07,.07,h,0xe0e3e2)
    if(y<3)for(let k=-1.1;k<1.2;k+=.22)s.box('steel',u+k,v+.16,y,.03,.03,h+.2,0xc3c6c5)
  }
  // The bow is a shallow arc struck from a centre behind the wall.
  const r=17,cv=v-r+3.1,a=.6,n=16
  drum(s,-2,cv,r,-a,a,-.4,3.5,n,k=>k>4&&k<11?0x2e3a40:panel)
  drum(s,-2,cv,r,-a,a,4.7,7.6,n,()=>0x5d8386)
  const p=(t:number,q:number,y:number):Point=>[-2+q*Math.sin(t),cv+q*Math.cos(t),y]
  for(let k=0;k<=n;k++)s.rod(p(-a+2*a*k/n,r+.04,4.7),p(-a+2*a*k/n,r+.04,7.6),.045,0xe3e7e5)
  for(const y of [5.7,6.65])for(let k=0;k<n;k++)s.rod(p(-a+2*a*k/n,r+.04,y),p(-a+2*a*(k+1)/n,r+.04,y),.04,0xe3e7e5)
  for(const [lo,hi,q,e] of [[3.5,4.7,r+1.5,.68],[7.6,9.1,r+.8,.6]] as const){
    drum(s,-2,cv,q,-e,e,lo,hi,n,()=>orange)
    for(let k=0;k<n;k++){
      const t=-e+2*e*k/n,w=-e+2*e*(k+1)/n
      s.quad(0xd8d3c8,p(t,q,lo),p(w,q,lo),p(w,r-4,lo),p(t,r-4,lo))
      s.quad(0xd3d4d1,p(t,q,hi),p(w,q,hi),p(w,r-4,hi),p(t,r-4,hi))
    }
  }
  for(const u of [-5,1])s.box('paint',u,cv+r+.2,3.05,4.4,.14,.56,blue)
  // Half-round board for the name on the roof line.
  for(let k=0;k<12;k++){
    const f=(j:number):Point=>[-2+3.6*Math.cos(Math.PI*j/12),v+1.6,8.9+2.5*Math.sin(Math.PI*j/12)]
    s.quad(0xaab4bd,[-2,v+1.6,8.9],[-2,v+1.6,8.9],f(k),f(k+1))
  }
  for(let i=0;i<3;i++)s.box('base',-2,front+1.6+.4*i,.3-.16*i,30,2.2,.4,0xbdbab2)
  s.box('base',0,-1,.1,2*half+.1,2*front-1.9,.9,0xaeb0ae)
  s.box('base',half-3,-1,4.2,6.1,2*front-1.4,9.2,pale)
  if(labels.exterior)s.sign(labels.exterior,-2,v+1.75,9.8,6,1.2)
  s.box('base',-half+.4,front-1.9,3.9,.9,.5,9,white)
}
