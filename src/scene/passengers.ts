import * as T from 'three'
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js'
import {arrivalWindow,type Simulation} from '../simulation.ts'
import type {Train} from '../train/index.ts'
import {priorityPlan,seatDensity,seatPlan} from '../train/seated-load.ts'
import {Boarding,exitWalk,platformLane,terminalQueue,type Rider,type SeatedRider} from './boarding.ts'
import {platformExits} from './platform-access.ts'
import {hasLongBench,lightRailProfile,mouldedSeat,saloonProfile,seatKind} from '../train/saloon-profile.ts'
import {lineFiveBench} from '../train/line5.ts'
import {airportBench} from '../train/airport-interior.ts'

type Point=[number,number,number]
const clothes=[0x303342,0xb1a392,0x637887,0x272729,0x792938,0xebe2ce,0x36433c,0x353941,0x605e55,0x693f59]
const jeans=[0x303039,0x2e405c,0x26252c,0x252830,0x484445,0x505560,0x4a5f78,0x282832,0x36353b,0x3a2e38]
const skin=[0xbf876b,0xe3b295,0xdbab8f,0xab7359,0xe4b698,0xd59d7f,0xb98469,0xf0c0a1,0xc68e73,0xd69f87]
const black=0x18171d
const tau=2*Math.PI

// Each outfit/pose is one indexed mesh. Local origin at floor, looking +Z.
// Cross-sections keep jacket shoulders, hips and knees distinct in profile.
export function commuter(id:number,sitting:boolean,chair?:T.BufferGeometry):T.BufferGeometry{
  const parts:T.BufferGeometry[]=[]
  const jacket=clothes[id],trousers=jeans[id],face=skin[id]
  const senior=id>=8
  const hair=[0x211d1c,0x402b25,0x18181e,0x312522,0x201b20,0x50372f,0x555053,0x302323,0xbcbab4,0x918c8b][id]
  function part(g:T.BufferGeometry,color:number,shade?:number[]){
    const rgb=new T.Color(color)
    const colors=new Float32Array(g.attributes.position.count*3)
    for(let i=0;i<colors.length;i+=3){
      const k=shade?.[i/3]??1
      colors[i]=rgb.r*k;colors[i+1]=rgb.g*k;colors[i+2]=rgb.b*k
    }
    g.setAttribute('color',new T.BufferAttribute(colors,3));g.deleteAttribute('uv');parts.push(g)
  }
  const oval=(c:number,[x,y,z]:Point,w:number,h:number,d:number,angle=0)=>
    part(new T.SphereGeometry(1,9,6).scale(w/2,h/2,d/2).rotateX(angle).translate(x,y,z),c)
  const panel=(c:number,[x,y,z]:Point,w:number,h:number,d:number,angle=0)=>
    part(new T.BoxGeometry(w,h,d).rotateX(angle).translate(x,y,z),c)
  function limb(c:number,start:Point,end:Point,r:number,s:number){
    const from=new T.Vector3(...start),to=new T.Vector3(...end),delta=to.clone().sub(from)
    const g=new T.CylinderGeometry(s,r,delta.length(),6)
    g.applyQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0,1,0),delta.normalize()))
    part(g.translate(...from.lerp(to,.5).toArray()),c)
  }
  // Rows run from bottom to top. Bake occlusion into the shared linear
  // vertex colours; neither renderer needs a texture or an extra draw.
  function surface(c:number,rows:number,cols:number,wrap:boolean,
    sample:(row:number,col:number)=>[number,number,number,number]){
    const points:number[]=[],indices:number[]=[],shade:number[]=[]
    for(let r=0;r<rows;r++)for(let n=0;n<cols;n++){
      const [x,y,z,k]=sample(r,n)
      points.push(x,y,z);shade.push(k)
      const i=r*cols+n,j=r*cols+(n+1)%cols
      if(r&&(wrap||n<cols-1))indices.push(i-cols,j-cols,j,j,i,i-cols)
    }
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(points,3))
    g.setIndex(indices);g.computeVertexNormals()
    part(g,c,shade)
    return g
  }
  // Sweep compressed and flared cloth sections between joint centres.
  // The small diagonal offsets break the silhouette at flexion creases.
  function fabric(c:number,start:Point,end:Point,rings:number[][]){
    const axis=new T.Vector3(...end).sub(new T.Vector3(...start)),len=axis.length()
    const rot=new T.Quaternion().setFromUnitVectors(new T.Vector3(0,1,0),axis.normalize())
    surface(c,rings.length,10,true,(r,n)=>{
      const [t,w,k,fold=0]=rings[r],a=tau*n/10
      return [w*Math.sin(a),len*t+fold*Math.cos(a),w*Math.cos(a),k*(.91+.09*Math.sin(3*a+r*.24))]
    }).applyQuaternion(rot).translate(...start)
  }
  const hip=sitting?.528:.893
  const lean=senior?.121:sitting?.036+(id%4)*.025:[.012,.034,.048,.022,-.006,.01,.041,.025][id]
  const phone=!senior&&id%4!==0&&id!==5
  const head=hip+.685,z=lean+(phone?.074:.012)
  // Fitted outerwear, collar, seam, scarf.
  const cut=[1,.91,.98,1.03,.93,.96,1,.9,1.04,.98][id],lapel=id===0||id===1||id===4||senior
  const hem=lapel?-.075:.018
  const coat=[
    [hem,.154,.098,.48,0],[hem+.009,.184,.131,.82,0],[hem+.03,.18,.128,1,0],
    [.098,.175,.136,.91,.02],[.125,.17,.121,.54,.023],[.146,.171,.132,1.05,.025],
    [.207,.16,.123,.76,-.015],[.254,.16,.124,.98,-.02],[.387,.182,.133,1,0],
    [.457,.19,.11,.95,0],[.5,.176,.091,1.04,0],[.535,.083,.069,.68,0],[.546,.044,.042,.4,0]]
  function torso(row:number,a:number,extra=0):[number,number,number,number]{
    const [h,w,d,k,fold]=coat[row],u=Math.sin(a),v=Math.cos(a)
    const y=h+fold*Math.sin(a*2+id)+.009*u*(id%2?1:-1)
    const drape=Math.sin(a*8+id+y*3)*.004
    return [w*cut*u,hip+y,(d+drape+extra)*v+lean*y*2,k*(.87+24*drape-.24*u*u)]
  }
  surface(jacket,coat.length,24,true,(r,n)=>torso(r,tau*n/24))
  // Vary the opening and underlayer independently of the outer fabric.
  const lining=[0xa5b2bd,0x51433c,0xd2cbbb,0x494b50,0xc9b599,0x716a61,0xb7b09b,0x25262b,0x484840,0xdbcdb3][id]
  const opening=[.26,.11,.32,.5,.19,.44,.36,.5,.3,.22][id]
  const half=(r:number)=>Math.max(.016,(coat[r][0]-opening)*1.72)
  surface(lining,coat.length,7,false,(r,n)=>{
    const [x,y,z,k]=torso(r,(n-3)*half(r)/3,.005)
    return [x,y,z,k*(n===0||n===6?.48:.94)]
  })
  if(lapel)for(const s of [-1,1]){
    surface(jacket,5,3,false,(r,n)=>{
      const a=half(7+r)-.012,width=[.02,.16,.34,.16,.35][r]
      const [x,y,z]=torso(7+r,s*a+(s===1?n:2-n)*s*width/2,.009)
      return [x,y,z,n===1?1.34:.87]
    })
  }
  limb(face,[0,hip+.49,lean],[0,head-.04,z],.054,.047)
  fabric(lapel?jacket:0x363339,[0,hip+.51,lean],[0,hip+.562,lean],[[0,.08,.65],[.88,.073,1],[1,.051,.56]])
  if(id===9)oval(0xd2c3a5,[0,hip+.508,lean+.022],.235,.114,.213)
  // A flat woven strap follows the coat around the shoulder and across
  // the chest. Keep the bag in both poses for the stand-to-sit morph.
  const bag=id===4||id===9
  if(bag||id===2){
    const leather=id===9?0x6a5147:0x342d2c
    surface(leather,9,3,false,(r,n)=>{
      const row=r+3,a=.88-1.8*r/8
      const [x,y,z]=torso(row,a+(n-1)*.105,.018)
      return [x,y,z,n===1?1.2:.58]
    })
    if(bag){
      const depth=sitting?.242:.193
      surface(leather,6,12,true,(r,n)=>{
        const a=tau*n/12,u=Math.sin(a),v=Math.cos(a)
        const radius=[.1,.92,1,.98,.88,.05][r]
        return [.017+.147*radius*u,hip+[.04,.046,.071,.158,.183,.188][r],
          depth+.066*radius*v*(1+.48*u*u),[.36,.5,.9,1,.66,.56][r]]
      })
      panel(0x917956,[.017,hip+.134,depth+.065],.039,.019,.007)
    }
  }
  // Keep the gaze pivot's index range explicit: a high collar isn't hair,
  // and long hair below the shoulders still needs to turn with the face.
  const first=parts.length
  const mask=id===1||id===5,glasses=id===2||id===5||id===6||senior
  // Dimensions in mm. Taper the lower face independently of the temples.
  const jaw=[5,-4,-1,3,-6,1,4,-3,6,2][id]
  const chin=[-4,1,4,-2,5,0,-1,3,-3,2][id]
  const eyeSpan=[32,30,31,33,31,32,30,33,32,31][id]
  const profile=[
    [-112,9,68,54,0,.55],[-105,29,82,21,0,.79],[-88,48,86,-5,0,.94],
    [-73,57,86,-39,0,.92],[-62,62,90,-54,0,.95],[-48,68,91,-70,2,.95],
    [-41,70,91,-78,10,.96],[-35,72,92,-84,19,.99],[-28,74,93,-89,14,1],
    [-17,76,94,-94,8,.99],[-7,77,93,-98,7,.97],[6,78,96,-101,4,.98],[31,78,94,-100,0,1],
    [65,69,82,-82,0,.92],[97,39,50,-49,0,.75],[112,8,10,-13,0,.6]]
  const angles=[0,.085,.18,.3,.44,.59,.78,1,1.32,1.63,2,2.4,2.78]
  const arc=[...angles,Math.PI,...angles.slice(1).reverse().map(a=>tau-a)]
  const warmth:number[]=[]
  const skull=surface(face,profile.length,arc.length,true,(r,n)=>{
    const [h,w,f,b,nose,k]=profile[r],a=arc[n],u=Math.sin(a),v=Math.cos(a)
    const taper=ease((-h-24)/64),x=u*(w+jaw*taper)
    // Local falloff avoids painting horizontal stripes around the head.
    const spot=(cx:number,cy:number,rx:number,ry:number)=>v<=0?0:
      Math.exp(-(((Math.abs(x)-cx)/rx)**2+((h-cy)/ry)**2))
    const cheek=spot(43,-30,24,19),socket=spot(eyeSpan,-7,20,10)
    const bridge=nose*spot(0,h,10,1)*(mask?.62:1)
    const alar=spot(12,-39,6,6),shadow=spot(7,-43,11,4)
    const depth=(f+b)/2+v*(f-b)/2+bridge+7*alar+(mask?-1:4)*cheek-4*socket
    warmth.push(cheek+.6*alar+.48*spot(0,-35,11,7)+.32*spot(0,-62,24,10))
    const occlusion=.16*socket+.31*shadow+.13*spot(0,-72,19,5)+.09*spot(51,12,21,20)
    return [x*.001,head+(h+chin*taper)*.001,z+depth*.001,k*(1-.14*u*u-occlusion)]
  })
  const tint=skull.attributes.color
  warmth.forEach((w,i)=>tint.setXYZ(i,tint.getX(i)*(1+.055*w),tint.getY(i)*(1-.17*w),tint.getZ(i)*(1-.12*w)))
  // Sweep from a parted, scalloped hairline over the crown to the nape.
  // Part, fringe height, nape, crown, lateral fullness and curl (mm).
  const [parting,fringe,nape,crown,full,curl]=[
    [.51,50,-46,124,86,2],[-.33,54,-154,129,96,4],[.59,37,-58,138,91,3],
    [-.46,28,-38,122,86,4],[.12,65,-224,127,92,2],[-.61,40,-84,134,98,6],
    [.36,56,-50,123,87,2],[-.28,47,-192,135,99,6],[.6,83,-48,118,85,2],[-.19,62,-61,124,90,3]
  ][id]
  surface(hair,13,48,true,(r,n)=>{
    const a=tau*n/48,u=Math.sin(a),v=Math.cos(a),t=Math.max(0,r-1)/11
    const sweep=a+parting*t*1.6+.06*Math.sin(t*8+id)
    const lock=Math.sin(9*sweep+id)+.55*Math.sin(17*sweep)
    const split=Math.exp(-52*(u-parting)**2)*Math.max(0,v)
    const front=fringe+19*split-23*u*u+22*parting*u
    const crop=nape> -65?Math.max(0,1-Math.abs(v)*2)*35:0
    const border=T.MathUtils.lerp(nape+v*24+crop,front,ease((v-.23)/.47))+curl*lock
    // Keep crown rows level even on shoulder-length styles. Turn the
    // first ring inward so the fringe casts a dark edge, not a paper cut.
    const base=Math.max(28,border+9)
    const h=r<2?border:r<5?T.MathUtils.lerp(border,base,(r-1)/4):
      base+(crown-base)*Math.sin((r-5)*Math.PI/14)
    const radius=Math.sqrt(Math.max(.00001,1-(Math.max(0,h-20)/(crown-20))**2))
    const fall=ease(-h/160),lift=Math.sin(t*Math.PI)
    const volume=radius*(1-.055*split+.008*curl*lock+.045*lift*Math.sin(a*3+id))*(r===0?.76:1)
    const x=u*(full+fall*curl*Math.sin(h*.055+id))*volume-parting*23*t*t
    const d=v*(112+curl+5*lift)*volume-28*fall
    return [x*.001,head+h*.001,z+d*.001,
      (.72+.22*lock+.37*lift-.26*split)*(r===0?.36:r===1?.74:1)]
  })
  // The back of the cut is visible past the neck on the longer styles.
  if(nape< -120)surface(hair,4,17,false,(r,n)=>{
    const a=(n-8)*.21,h=(nape-17+curl*Math.sin(7*a))*(1-r/3)
    return [.082*Math.sin(a),head+h*.001,z-.091*Math.cos(a)-.018,.37+.13*Math.sin(9*a)]
  })
  if(id===9)oval(hair,[0,head+.037,z-.113],.103,.099,.105)
  if(mask){
    // Pleated mask wrapped under the jaw and tied behind the ears.
    const v:number[]=[],f:number[]=[]
    for(let row=0;row<5;row++){
      const h=[-.108,-.087,-.062,-.039,-.017][row]
      for(let col=0;col<=10;col++){
        const u=(col-5)/5,lift=Math.abs(u),i=v.length/3
        v.push(u*.076,head+h+(.046-row*.015)*lift,z+[.058,.09,.103,.107,.107][row]-(.048+row*.007)*lift**1.65)
        if(row&&col)f.push(i-12,i-11,i,i,i-1,i-12)
      }
    }
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(v,3));g.setIndex(f);g.computeVertexNormals()
    part(g,0xe5e6e5)
    for(const s of [-1,1])for(const y of [-.062,-.032])
      limb(0xf3eee8,[s*.075,head+y,z+.03],[s*.085,head-.009,z-.011],.0015,.0015)
  }else{
    const width=[23,21,22,24,20,21,23,22,24,21][id]
    surface(id%3===1?0xad5958:0x985c51,5,11,false,(r,n)=>{
      const u=(n-5)/5,k=1-u*u
      const bow=1.7*Math.exp(-((Math.abs(u)-.29)**2)/.03)
      const y=-63+chin*.43+(id%3-1)*1.5*u*u+k*[-5,-1,0,1,4+bow][r]
      return [u*width*.001,head+y*.001,z+.0915-.006*u*u+k*[0,.002,.001,.002,0][r],[.93,1.13,.25,.5,.81][r]]
    })
    for(const s of [-1,1])oval(0x673e37,[s*.009,head-.041,z+.101],.006,.003,.005)
  }
  if(glasses)limb(black,[-.011,head,z+.104],[.011,head,z+.104],.002,.002)
  for(const s of [-1,1]){
    oval(face,[s*.077,head-.019,z+.004],.024,.055,.03,-.18)
    oval(0x995f4d,[s*.082,head-.016,z+.014],.011,.032,.012,-.18)
    const eyeY=head-.008,eyeX=s*eyeSpan*.001
    const tilt=[1,2,0,1.5,2,.5,0,1,-1,-.5][id]*.001
    const opening=senior?.003:phone?.0033:.0042
    // The iris follows the lid aperture rather than protruding as a ball.
    const eye=surface(0xeadcd1,4,13,false,(r,n)=>{
      const u=(n-6)/6,x=eyeX+u*.014
      return [x,eyeY+tilt*s*u+[-.78,-.2,.6,1][r]*opening*(1-u*u),
        z+.092-7.8*x*x-.001*u*u,[.58,.85,.76,.39][r]]
    })
    const iris=eye.attributes.color
    for(let r=0;r<4;r++)for(let n=4;n<=8;n++){
      const k=r===0?1.5:r===1&&n===5?4:1
      iris.setXYZ(r*13+n,.021*k,.014*k,.012*k)
    }
    for(const brow of [false,true]){
      surface(brow?(senior?0x66554b:0x45302a):0x382526,2,13,false,(r,n)=>{
        const u=(n-6)/6,x=eyeX+u*(brow?.02:.014)
        const y=brow?.015+id%3*.0015+.004*(1-u*u)+s*u*tilt:opening*(1-u*u)+s*u*tilt
        return [x,eyeY+y+r*(brow?.005:.0016)*(1-.75*u*u),
          z+(brow?.098:.0925)-7.8*x*x-.001*u*u,.81+.32*u*u]
      })
    }
    if(senior){
      oval(0xaa735d,[s*.044,head-.025,z+.081],.032,.002,.004)
      if(id===8)oval(hair,[s*.016,head-.052,z+.091],.035,.011,.013)
    }
    if(glasses){
      part(new T.TorusGeometry(.025,.0018,4,15).scale(1.1,.81,1)
        .rotateY(s*.22).translate(s*.036,head-.007,z+.099),id===6?0x938669:black)
      limb(black,[s*.063,head,z+.092],[s*.084,head+.006,z],.002,.002)
    }
  }
  for(const g of parts.slice(first)){
    g.translate(0,-head,-z).rotateX(phone?.37:senior?.12:.034).rotateY([-.21,.08,-.1,.025,.29,-.05,.06,.14,-.13,.16][id]).translate(0,head,z)
  }
  const last=parts.length
  const phoneX=[0,-.025,.032,.002,0,0,-.046,.018,0,0][id]
  const phoneY=hip+[0,.256,.344,.226,0,0,.285,.313,0,0][id]
  for(const s of [-1,1]){
    const grip=phone&&(id===6?s<0:id===2?s>0:true)
    const a:Point=[s*.154*cut,hip+.443,lean]
    const b:Point=[s*(sitting?.166:.192),hip+.174+s*.014,lean+(grip?.082:bag?.07:.02)]
    const rest:Point=bag?[s*.066,hip+.208+s*.009,(sitting?.204:.254)+s*.015]:
      id===5&&sitting?[s*.034,hip+.111,.231+s*.022]:
      sitting?[s*.084,hip+.095,.282+s*.025]:[s*.198,hip-.066,.083+s*.03]
    const c:Point=grip?[phoneX+s*.05,phoneY-.029+s*.007,lean+.259]:rest
    fabric(jacket,b,a,[[-.1,.032,.54],[0,.055,.78],[.08,.059,1,.01],[.14,.051,.48,.014],
      [.19,.057,.94,.014],[.4,.059,.85],[.85,.068,1],[1,.066,1.1],[1.15,.056,1],[1.22,.02,.89]])
    fabric(lining,c,b,[[0,.014,.26],[0,.038,.42],[.02,.041,.83],[.13,.042,.7]])
    fabric(jacket,c,b,[[.13,.042,.48],[.16,.047,1],[.56,.054,.91],
      [.69,.05,.52,-.018],[.77,.059,1,-.014],[.87,.054,.65,.006],[.96,.058,.95],[1.14,.035,.62],[1.18,.004,.4]])
    const [x,y,d]=c
    const wrist:Point=[x,y,d]
    const palm:Point=grip?[x,y+.028,d+.006]:sitting?[x,y-.008,d+.061]:[x,y-.066,d+.018]
    limb(face,wrist,palm,.025,.023)
    oval(face,palm,.041,grip?.072:.069,.047,sitting&&!grip?1.4:.3)
    for(let i=0;i<4;i++){
      const offset=(i-1.5)*.015,len=.048-.006*Math.abs(i-1)
      const [px,py,pz]=palm
      const base:Point=grip?[px,py+offset,pz+.013]:[px+s*offset,py,pz]
      const tip:Point=grip?[px-s*len,py+offset-.006,pz+.018+offset*.5]:
        sitting?[base[0],py-.016,pz+len]:[base[0]-s*.009,py-len,pz+.008]
      limb(face,base,tip,.009,.006)
      oval(face,tip,.013,.013,.014)
    }
    limb(face,palm,[palm[0]-s*.026,palm[1]+(grip?.037:-.016),palm[2]+(grip?-.022:.029)],.013,.009)
    const knee:Point=[s*(.081+.008*(id%4)),.491,sitting?.374:.037]
    const foot:Point=[s*(.086+.013*(id%4)),.118,sitting?.328+s*.049:.026*s*(id%3)]
    fabric(trousers,knee,[s*.084,hip,0],[[-.16,.031,.45],[-.1,.066,.75],[0,.075,1],
      [.09,.069,.58,.014],[.15,.076,.91,.012],[.58,.086,.9],[.94,.096,.62],[1.18,.081,.48]])
    fabric(trousers,foot,knee,[[-.09,.052,.48],[-.07,.062,.91],[.025,.058,.68,.016],
      [.073,.064,.95,.018],[.17,.054,.66,-.018],[.52,.064,.89],[.82,.066,.94],
      [.87,.061,.55,.014],[.93,.073,.96,.01],[1,.074,1],[1.14,.052,.83],[1.19,.012,.59]])
    // Shape the vamp down towards the toe, with a separate flat outsole.
    const trainer=id===2||id===3||id===5||id===7
    const shoe=trainer?(id===3?0xd6d4cd:0x444953):id%2?0x493633:0x24232a
    const welt=[.031,.059,.132,.053,.94]
    function footwear(color:number,rings:number[][]){
      surface(color,rings.length,12,true,(r,n)=>{
        const [h,w,d,offset,k]=rings[r],a=tau*n/12,v=Math.cos(a)
        return [w*Math.sin(a)*(1+.15*v),h,offset+d*v,k*(1-.13*v*v)]
      }).rotateY(s*(.06+.035*(id%4))).translate(foot[0],0,foot[2])
    }
    footwear(trainer?0xbebbb1:0x302e2c,[[.003,.002,.004,.05,.33],[.003,.057,.128,.053,.46],
      [.013,.06,.133,.053,.82],welt])
    footwear(shoe,[welt,[.052,.058,.129,.052,.72],[.076,.055,.114,.041,1],
      [.094,.056,.083,.012,.83],[.128,.053,.059,0,.69],[.128,.017,.02,0,.38]])
  }
  if(phone){
    panel(black,[phoneX,phoneY,lean+.27],.078,.155,.013,.49)
    panel(0x96adb7,[phoneX,phoneY,lean+.262],.072,.14,.002,.49)
  }
  if(!sitting&&id%2){
    oval(0x37383e,[0,hip+.26,-.136],.35,.477,.195)
    for(const s of [-1,1])limb(0x444249,[s*.125,hip+.515,.059],[s*.14,hip+.145,.088],.019,.015)
  }
  const merged=mergeGeometries(parts)
  const offset=(end:number)=>parts.slice(0,end).reduce((n,p)=>n+p.index!.count,0)
  merged.userData.gaze=[offset(first),offset(last)]
  for(const p of parts)p.dispose()
  if(!sitting){
    // Opposing strides and a small lift of the trailing shoe. Instance
    // weights keep people out of step without cloning the eight outfits.
    const p=merged.attributes.position
    const [stride,left,right,sit]=[0,1,2,3].map(()=>new Float32Array(p.count*3))
    // The meshes share vertex order up to the standing rider's backpack.
    // Fold it against the coat while matching the seated pose exactly.
    const seat=chair??commuter(id,true),q=seat.attributes.position
    for(let i=0;i<p.count;i++){
      const leg=Math.max(0,1-p.getY(i)/hip),side=Math.sign(p.getX(i))
      stride[3*i+2]=side*.25*leg
      const lift=side<0?left:right
      lift[3*i+1]=.07*leg
      sit[3*i]=(i<q.count?q.getX(i):0)-p.getX(i)
      sit[3*i+1]=(i<q.count?q.getY(i):.68)-p.getY(i)
      sit[3*i+2]=(i<q.count?q.getZ(i):-.08)-p.getZ(i)
    }
    if(!chair)seat.dispose()
    merged.morphTargetsRelative=true
    merged.morphAttributes.position=[stride,left,right,sit].map(a=>new T.BufferAttribute(a,3))
  }
  return merged
}

const mat=new T.Matrix4(),scale=new T.Vector3(),turn=new T.Quaternion(),up=new T.Vector3(0,1,0)
const point=new T.Vector3(),destination=new T.Vector3()
const ease=(n:number)=>{const q=Math.max(0,Math.min(1,n));return q*q*(3-2*q)}
const angle=(a:number,b:number,q:number)=>a+Math.atan2(Math.sin(b-a),Math.cos(b-a))*ease(q)
export class Passengers {
  private scene:T.Scene
  private material=new T.MeshStandardMaterial({vertexColors:true,roughness:.88})
  private people=new Map<number,T.InstancedMesh>()
  private boarding=new Boarding()
  private unloading=new Map<number,ReturnType<typeof terminalQueue>>()
  private seatLoad?:number
  private loadTime=0
  private last=''
  private lastMovement=-1
  constructor(scene:T.Scene){this.scene=scene}
  private add(id:number,seated:boolean,yaw:number,h:number,standing=false,stride=0,lift=0,sit=0){
    const key=id+(seated?10:standing?24:0)
    let mesh=this.people.get(key)
    if(!mesh){
      const geometry=seated?undefined:standing?this.people.get(id)?.geometry:this.people.get(id+24)?.geometry
      mesh=new T.InstancedMesh(geometry??commuter(id,seated,this.people.get(id+10)?.geometry),this.material,64)
      if(!seated){
        mesh.morphTargetInfluences=[0,0,0,0]
        mesh.setMorphAt(0,mesh) // Allocate the texture at full capacity.
      }
      mesh.count=0;mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
      mesh.name=seated?(id===8?'교통약자석 노년 남성':id===9?'교통약자석 노년 여성':'객실 승객'):
        standing?'입석 승객':'승강장 승객'
      mesh.receiveShadow=true
      this.people.set(key,mesh)
    }
    if(mesh.count>=64)return
    if(mesh.morphTexture){
      mesh.morphTargetInfluences![0]=stride
      mesh.morphTargetInfluences![1]=Math.max(0,-lift)
      mesh.morphTargetInfluences![2]=Math.max(0,lift)
      mesh.morphTargetInfluences![3]=sit
      mesh.setMorphAt(mesh.count,mesh)
    }
    mat.compose(point,turn.setFromAxisAngle(up,yaw),scale.set(.98,h,1))
    mesh.setMatrixAt(mesh.count++,mat)
  }
  update(t:Train,s:Simulation,car:number,eye:T.Vector3,enabled:boolean,endTime=0){
    const c=s.course,st=c.nearest(s.position)
    const hour=(s.plan.service?s.serviceTime:s.environmentStart/1000+32400+s.elapsed)/3600
    // The Seoul express bypasses all nine Guro platform faces.
    const bypass=st.stop?.code==='141'&&c.track.han?.road==='main'||!!st.absent
    const near=!bypass&&Math.abs(st.d-s.position)<st.half+c.halfTrain+85
    // Door positions follow the actual stop, including short stops and overruns.
    const aligned=s.current===st&&Math.abs(s.position-st.d)<=arrivalWindow&&!s.speed
    const marker=aligned?s.position:st.d
    const terminal=aligned&&s.phase==='end'&&s.doors===1&&st===s.final
    const stop=(s.phase==='driving'?s.target:s.current)?.stop??st.stop
    const load=seatDensity(hour,stop?.name,stop?.transfers?.length)
    const now=s.elapsed??0,change=Math.max(0,now-this.loadTime)*.068
    this.loadTime=now
    const density=this.seatLoad=this.seatLoad===undefined?load:Math.min(this.seatLoad+change,Math.max(this.seatLoad-change,load))
    const movement=this.boarding.update(s,st,t.cars.length*t.doors.length,load,endTime)
    const carBody=t.cars[car]
    // Seated instances inherit the bogie yaw, body roll and vertical movement.
    // Rebuild their matrices only on a change of seat, view or station.
    const local=point.copy(eye)
    carBody.worldToLocal(local)
    const inside=Math.abs(local.x)<t.width/2&&Math.abs(local.z)<t.length/2
    const ex=inside?Math.round(local.x*10):0,ez=inside?Math.round(local.z*10):0
    const token=enabled?[car,st.index,near,aligned,Math.round(density*1000),inside,ex,ez,terminal?endTime:-1].join('/'):'off'
    const rebuild=this.last!==token
    if(!rebuild&&this.lastMovement===movement)return
    this.last=token;this.lastMovement=movement
    for(const [id,m] of this.people)if(rebuild||id<10||id>=24){m.count=0;m.visible=false}
    if(!enabled)return
    const spec=c.line.train
    const bench=spec.code==='Ke'?airportBench:saloonProfile(spec)??lightRailProfile(spec.code)
    // Leave a gap at the player's seat and at the vertical handrails.
    const rear=car>0&&car===t.cars.length-1,orientation=rear?-1:1
    const seats=bench?.count??6
    const banks=(spec.code==='Kj'||spec.code==='Kp'?1:2)*(t.doors.length-1)
    const nextSeat=seatPlan(car,density,seats,banks,spec)
    const nextPriority=spec.code==='Kg'?priorityPlan(car,density,seats,banks,spec):undefined
    const seated:SeatedRider[]=[]
    const senior=(person:{style:number,height:number},side:number,z:number)=>{
      seated.push({id:8+person.style%2,height:person.height*.976,side:orientation*side,z:orientation*z})
    }
    const layout=rebuild&&!this.unloading.has(car)
    if(layout)for(const sign of [-1,1])for(let j=1;j<t.doors.length;j++){
      const edge=spec.doorWidth*.5+.088
      const a=t.doors[j-1]+edge,b=t.doors[j]-edge
      const mid=(a+b)/2
      if(!hasLongBench(spec.code,sign,mid))continue
      const five=spec.code==='K5'?lineFiveBench(a,b):undefined
      const count=five?.length??bench?.count??Math.min(6,Math.floor((b-a)/.438))
      const pitch=bench?.pitch??(b-a)/count
      for(let k=0;k<count;k++){
        const z=five?(five[k].from+five[k].to)/2:spec.code==='K3'?mouldedSeat(spec,sign,mid,k).z:
          mid+(k-(count-1)/2)*pitch
        const kind=seatKind(spec,sign,mid,k)
        const priority=nextPriority?.(kind==='priority')
        const occupant=nextSeat(kind==='regular'&&(!!bench||!!five||Math.abs(z)>=.31))
        if(priority)senior(priority,sign,z)
        if(!occupant)continue
        const id=(occupant.style+(sign>0?2:0)+k)%8
        seated.push({id,height:occupant.height,side:orientation*sign,z:orientation*z})
      }
    }
    if(layout&&(saloonProfile(spec)||spec.code==='K5'||spec.code==='Ke')){
      const five=spec.code==='K5',edge=spec.doorWidth*.5+(five?.111:.088),cab=car===0||rear
      const nextSenior=priorityPlan(car,density,3,cab?2:4)
      for(const side of [-1,1])for(const end of cab?[1]:[-1,1]){
        if(spec.code==='Ke'&&(cab?side<0:end!==-side))continue
        if(side<0&&end>0&&(five||(spec.code==='K3'&&car%3===0)||
          (spec.code==='Ko'&&(car<2||car>=t.cars.length-2))))continue
        const a=end>0?t.doors.at(-1)!+edge:-t.length/2+(five?.386:.406)
        const b=end>0?t.length/2-(five?.386:.356):t.doors[0]-edge
        const mid=spec.code==='Ke'?end*8.735:(a+b)/2
        const count=spec.code==='Kb'&&side<0?2:3
        for(let k=0;k<3;k++){
          const occupant=nextSenior(k<count)
          if(!occupant)continue
          const z=mid+(k-(count-1)/2)*(bench?.pitch??.48)
          senior(occupant,side,z)
        }
      }
    }
    const sign=c.doorSide(st),access=platformExits(c,st)
    const sit=(r:SeatedRider)=>{
      point.set(r.side*(t.width/2-.398),t.floor,r.z)
      if(!inside||Math.hypot(point.x-ex*.1,r.z-ez*.1)>.62)this.add(r.id,true,-r.side*Math.PI/2,r.height)
    }
    if(!terminal)seated.forEach(sit)
    else{
      if(layout)this.unloading.set(car,terminalQueue(seated,t.doors))
      for(const [coach,queue] of this.unloading)for(const q of queue){
        if(q.done)continue
        const r=q.rider,age=endTime-q.start
        if(age<=0){if(car===coach)sit(r);continue}
        const dz=t.doors[q.door],startX=r.side*(t.width/2-.398)
        const x=sign*platformLane(access,st.edge,r.id),exit=endTime-q.atDoor
        const outside=Math.abs(x)/q.pace
        if(exit>=outside){
          q.done=true
          this.boarding.walkers.push({station:st,offset:marker-st.d,door:coach*t.doors.length+q.door,rider:r,start:now+q.atDoor+outside})
          continue
        }
        const body=t.cars[coach],stand=ease(age/q.rise)
        const cross=ease((age-q.rise)/q.aisle)
        const along=Math.max(0,Math.min(1,1+exit/(q.walk||.001)))
        const aisleYaw=dz>r.z?0:Math.PI
        const heading=angle(-r.side*Math.PI/2,aisleYaw,(cross-.48)*2)
        const yaw=angle(heading,sign*Math.PI/2,1+exit/.38)
        const step=Math.max(0,age-q.rise)*q.pace*Math.PI/.53
        const stride=Math.sin(step),lift=Math.cos(step)*ease((age-q.rise)*4)
        if(exit<0){
          const lateral=startX*(1-cross)+r.side*.2*cross*(1-along)
          point.set(lateral,t.floor,r.z+(dz-r.z)*along)
          body.localToWorld(point)
        }else{
          const distance=marker+c.halfTrain-(coach+.5)*t.length-dz
          const p=c.place(distance,x,t.floor-.026)
          const reach=q.pace*exit
          point.set(sign*Math.min(t.width/2,reach),t.floor,dz)
          body.localToWorld(point)
          point.lerp(destination.set(p.x,p.y,p.z),Math.max(0,(reach-t.width/2)/(Math.abs(x)-t.width/2)))
        }
        if(inside&&coach===car&&Math.hypot(point.x-eye.x,point.z-eye.z)<.48)continue
        point.y+=.014*stride*stride
        this.add(r.id,false,body.rotation.y+yaw,r.height,false,stride,lift,1-stand)
      }
    }
    for(const [i,d] of this.boarding.doors.entries()){
      const coach=Math.floor(i/t.doors.length),dz=t.doors[i%t.doors.length]
      const distance=marker+c.halfTrain-(coach+.5)*t.length-dz
      const slot=dz+Math.sign(dz||1)*.74
      // q goes from the standing place through the centre of the door
      // to the platform. Keep the queue clear of the outward path.
      const show=(person:Rider,q:number,lane:number,leaving:boolean)=>{
        // Interpolating between separated doorways would put riders in the
        // track bed. Keep unfinished walkers at their point of departure.
        if(!aligned&&q>0&&q<1)q=leaving?0:1
        if(!q){
          if(coach!==car)return
          point.set(.03,t.floor,slot)
          if(!inside||Math.hypot(point.x-ex*.1,slot-ez*.1)>.56)
            this.add(person.id,false,(person.id%2?1:-1)*1.4,person.height,true)
          return
        }
        if(!near)return
        const x=leaving?platformLane(access,st.edge,person.id):st.edge+1.04
        const p=c.place(distance+lane*1.03,sign*x,t.floor-.026)
        let yaw=p.yaw+sign*(leaving?1:-1)*(Math.PI/2+lane*.64)
        let stride=0,lift=0
        if(q===1)point.set(p.x,p.y,p.z)
        else{
          const body=t.cars[coach],f=q*q*(3-2*q)
          const a=Math.min(1,f*2),b=Math.max(0,f*2-1)
          point.set(sign*a*t.width/2,t.floor,dz+(slot-dz)*(1-a)**2)
          body.localToWorld(point)
          destination.set(p.x,p.y,p.z)
          // Move away from the centreline only after clearing the screen doors.
          point.lerp(destination,b)
          const step=(leaving?q:1-q)*Math.PI*5
          stride=Math.sin(step)
          lift=Math.cos(step)*Math.min(1,10*q,10*(1-q))
          point.y+=.014*stride*stride
          const heading=sign*(leaving?1:-1)*(Math.PI/2+Math.sign(slot-dz)*(1-a)*.66+lane*b*.64)
          const delta=(person.id%2?1:-1)*1.4-heading
          yaw=body.rotation.y+heading+Math.atan2(Math.sin(delta),Math.cos(delta))*Math.max(0,1-5*q)
          if(inside&&coach===car&&Math.hypot(eye.x-point.x,eye.z-point.z)<.35)return
        }
        this.add(person.id,false,yaw,person.height,false,stride,lift)
      }
      if(d.aboard&&d.out<1)show(d.aboard,d.out,0,true)
      if(d.entering)show(d.entering,1-d.into,d.lane,false)
      if(d.waiting)show(d.waiting,1,-d.lane,false)
    }
    const walkers=this.boarding.walkers
    for(let i=walkers.length-1;i>=0;i--){
      const w=walkers[i]
      const station=w.station
      if(Math.abs(station.d-s.position)>station.half+c.halfTrain+220){walkers.splice(i,1);continue}
      const coach=Math.floor(w.door/t.doors.length)
      const distance=station.d+w.offset+c.halfTrain-(coach+.5)*t.length-t.doors[w.door%t.doors.length]
      const exits=station===st?access:platformExits(c,station)
      const side=c.doorSide(station),x=side*platformLane(exits,station.edge,w.rider.id)
      const pose=exitWalk(exits,distance,x,w.rider.id,(s.elapsed??0)+endTime-w.start)
      if(!pose&&exits.length){walkers.splice(i,1);continue}
      const p=c.place(pose?.d??distance,pose?.x??x,pose?.y??t.floor-.026)
      point.set(p.x,p.y+.014*(pose?.stride??0)**2,p.z)
      this.add(w.rider.id,false,p.yaw+(pose?.yaw??side*Math.PI/2),w.rider.height,false,pose?.stride,pose?.lift)
    }
    for(const [id,m] of this.people)if(m.count){
      if(!rebuild&&id>=10&&id<24)continue
      const parent=id>=10?carBody:this.scene
      if(m.parent!==parent)parent.add(m)
      m.visible=true;m.instanceMatrix.needsUpdate=true;m.computeBoundingSphere()
      if(m.morphTexture)m.morphTexture.needsUpdate=true
    }
  }
  dispose(){
    const geometries=new Set<T.BufferGeometry>()
    for(const m of this.people.values()){m.removeFromParent();geometries.add(m.geometry);m.dispose()}
    for(const g of geometries)g.dispose()
    this.people.clear();this.unloading.clear();this.material.dispose()
  }
}
