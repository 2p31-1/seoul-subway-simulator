import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import {canvasMap} from './materials.ts'
import {pavement} from './seoul-landmarks.ts'

type Kind='cup'|'pocha'|'cloth'|'fruit'
type Row={
  kind:Kind;x:number;z:number;angle:number;width:number;depth:number;count:number
}

// Same metre grid as seoul-streets. The centres and frontage directions are
// fitted to the mapped street edges. Module counts/widths are estimates, not
// a vendor register. Positive local Z is the customer side.
const rows:Row[]=[
  // 노량진로 174–178. The perforated steel BACK faces the railway.
  // https://korean.visitkorea.or.kr/detail/ms_detail.do?cotid=e334df57-cdd3-4b6c-80fc-e38284021042
  // https://map.kakao.com/?panoid=1212071323&pan=196&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=487963.0&urlY=1115042.0
  // https://map.kakao.com/?panoid=1212071332&pan=181&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=488036.0&urlY=1115022.0
  // Keep a walking aisle between the counters and the simplified blocks.
  {kind:'cup',x:-2875.31,z:5820.91,angle:.247,width:3.25,depth:1.42,count:5},
  {kind:'cup',x:-2849.9,z:5828.65,angle:.282,width:3.25,depth:1.42,count:6},
  // 석계역 1번 출구. The low row along the west side of the railway.
  // https://map.kakao.com/?panoid=1197569988&pan=105&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=514400.0&urlY=1143308.0
  // https://dalsoon-jang.tistory.com/211
  {kind:'pocha',x:7718,z:-5491,angle:1.268,width:6.2,depth:4.65,count:3},
  // 동인천역 북광장 중앙시장, 양키시장 아치 옆. Bedding at the corner.
  // https://map.kakao.com/?panoid=1214030454&pan=186&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=418774.0&urlY=1104736.0
  {kind:'cloth',x:-30533,z:10003,angle:.833-Math.PI,width:5.4,depth:4.2,count:3},
  // 송현시장 west approach (OSM 870799834). The red parasol and fruit
  // crates are on the north shopfront, clear of the narrow lane.
  // https://map.kakao.com/?panoid=1214032075&pan=82.2&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=418983.0&urlY=1104946.0
  // Red valance, parasol, produce crates and curb, August 2026:
  // https://map.kakao.com/?panoid=1214032085&pan=335&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=419033.0&urlY=1104948.0
  {kind:'fruit',x:-30427,z:9906.98,angle:-.032,width:3.1,depth:1.76,count:1},
  // Leave the utility pole between the parasol and the other two counters.
  {kind:'fruit',x:-30421.6,z:9906.81,angle:-.032,width:3.1,depth:1.76,count:2}
]

const roof=new T.BoxGeometry(),round=new T.SphereGeometry(.5,8,5)
const parasol=new T.ConeGeometry(.5,1,8)
const cylinder=new T.CylinderGeometry(.5,.5,1,10)
const signFace=new T.PlaneGeometry()
const produce=new T.IcosahedronGeometry(.5,1)
const menus={
  cup:['컵밥  •  볶음밥','김치제육  컵밥','덮밥  •  라면'],
  pocha:['산오징어   물회   꼼장어','닭발   오돌뼈   잔치국수','모둠회   해물파전   조개탕'],
  fruit:['청과','야채','송현재래시장'],
  cloth:['이불  •  침구','생활 잡화','원단  •  홈패션']
}

// Reuse a small set of Korean valances across the row. Lettering describes
// the merchandise; it does not assign a fictitious business to an address.
function valance(b:Batch,kind:Kind,index:number){
  const title=menus[kind][index%3],key='시장 '+title
  if(!b.kit.has(key)){
    if(typeof document==='undefined')return 'base'
    b.kit.sign(key,canvasMap(512,64,(ctx,w,h)=>{
      if(kind==='fruit'){
        ctx.fillStyle=index===1?'#bd4220':'#ac1734'
        ctx.fillRect(0,0,w,h)
        ctx.fillStyle='#ffe9d5'
        ctx.font='bold 37px "Apple SD Gothic Neo","Malgun Gothic",sans-serif'
        ctx.textAlign='right'
        ctx.fillText(title,w-22,46)
        return
      }
      ctx.fillStyle=kind==='pocha'?'#f3e8d8':kind==='cup'?'#852920':'#f9edb9'
      ctx.fillRect(0,0,w,h)
      ctx.fillStyle=kind==='cup'?'#fff8da':kind==='pocha'?'#352728':'#8f2318'
      ctx.textAlign='center';ctx.textBaseline='middle'
      ctx.font='bold 44px "Apple SD Gothic Neo","Malgun Gothic",sans-serif'
      ctx.fillText(title,w/2,35,w-20)
    }),.72)
  }
  b.ownSign(key)
  return key
}

// The shaded recess has a warm strip over the preparation bench. Shelves
// share one small map per merchandise type, including after a tile reload.
function shelves(b:Batch,kind:Kind){
  const key='시장 진열대 '+kind
  if(!b.kit.has(key)){
    if(typeof document==='undefined')return 'base'
    b.kit.sign(key,canvasMap(512,160,c=>{
      const fill=(x:number,y:number,w:number,h:number,color:string)=>{
        c.fillStyle=color;c.fillRect(x,y,w,h)
      }
      fill(0,0,512,160,'#342a25')
      const bar=kind==='pocha',cloth=kind==='cloth'
      const goods=cloth?['#9d8f8a','#9a6458','#6b7f81','#e1c997']:
        kind==='fruit'?['#697542','#a55031','#a38548','#77533d']:
        ['#43725c','#556042','#9c7137','#8c4e39']
      for(let i=0;i<3;i++){
        const y=41+i*49
        fill(0,y,512,5,'#898074')
        const width=cloth?49:bar?13:25
        for(let j=0;j<512/width;j++){
          const x=j*width+1,h=13+((i+3)*17+j*13)%10
          const color=goods[(i+j*3)%4]
          fill(x,y-h,width-2,h,color)
          if(bar)fill(x+4,y-h-9,4,10,color)
          fill(x,y-h*.68,width-2,bar?7:3,'#c1b39d')
        }
      }
      for(const x of [0,170,340,505])fill(x,0,7,160,'#5e534c')
      if(bar||kind==='cup'){
        for(let i=0;i<4;i++){
          const x=182+36*i
          fill(x,14,31,91,'#e7d5a8')
          c.textAlign='center';c.font='bold 19px sans-serif';c.fillStyle='#722a1b'
          const words=bar?['잔치국수','닭발','물회','해물파전']:['컵밥','제육','라면','김치']
          Array.from(words[i]).forEach((s,k)=>c.fillText(s,x+16,35+k*20))
        }
        fill(0,110,512,50,'#6c6560')
      }
    }),.53)
  }
  b.ownSign(key)
  return key
}

type Ground=Pick<SeoulLand,'ground'|'plantingClear'>

// Fit walkways to the rendered terrain triangles. In Songhyeon the packed
// street layer omits the narrow alley between the two shop fronts. Preserve
// its clear centre strip, with a granite curb and drainage channel each side.
function frontage(b:Batch,land:Ground,row:Row){
  const {kind,angle}=row,fruit=kind==='fruit',cloth=kind==='cloth'
  const dx=Math.cos(angle),dz=Math.sin(angle)
  const along=fruit?4:(row.count-1)*(row.width+.12)*(cloth?-.5:.5)
  const length=fruit?20:row.count*(row.width+.12)+1.2
  const width=fruit?10.7:cloth?10:kind==='cup'?3.3:6.1
  const back=fruit?-1:cloth?-3:kind==='cup'?-1.4:-2.9
  const point=(u:number,v:number)=>{
    const x=row.x+u*dx-v*dz,z=row.z+u*dz+v*dx
    return new T.Vector3(x,pavement(land,x,z),z)
  }
  const strip=(v:number,span:number,h:number,key:string,color:number)=>{
    const centre=point(along,v)
    const a=point(along+length/2,v).sub(point(along-length/2,v))
    const d=point(along,v+span/2).sub(point(along,v-span/2))
    // Local Y points to the back of the shop, so canvas Y runs toward
    // the street. Keep the paving slightly above the terrain.
    const plane=new T.Matrix4().makeBasis(a,d.negate(),new T.Vector3(0,1,0))
    centre.y+=h
    b.add(signFace,key,plane.setPosition(centre),color)
  }
  const key='Market paving '+kind
  if(!b.kit.has(key)&&typeof document!=='undefined'){
    const map=b.kit.keep(canvasMap(1024,512,(c,w,h)=>{
      const rng=random(7326),red=kind==='pocha'
      c.fillStyle='#736d64';c.fillRect(0,0,w,h)
      const tile=red?14:20,step=cloth?9:16
      for(let j=0;j<h/step;j++)for(let k=-1;k<w/tile;k++){
        const x=k*tile+(j%2)*tile*.5,y=j*step
        const level=Math.round((red?122:cloth?140:177)+rng()*32)
        c.fillStyle=red?'rgb('+level+',93,75)':'rgb('+level+','+(level-5)+','+(level-13)+')'
        c.fillRect(x,y,tile-1,step-1)
        c.fillStyle='#ffffff37';c.fillRect(x,y,tile-1,1)
      }
      if(fruit){
        const start=119
        c.fillStyle='#6d6964';c.fillRect(0,start,w,h-2*start)
        for(let i=0;i<80000;i++){
          c.fillStyle=rng()>.5?'#29272230':'#eeeae026'
          c.fillRect(rng()*w,start+rng()*(h-2*start),1.5,1.5)
        }
        for(const y of [start,h-start-12]){
          c.fillStyle='#413e3990';c.fillRect(0,y,w,12)
          for(let x=4;x<w;x+=239){
            c.fillStyle='#343637';c.fillRect(x,y,30,12)
            c.fillStyle='#888681'
            for(let i=1;i<30;i+=3)c.fillRect(x+i,y,1,12)
          }
        }
      }
      const shadow=c.createLinearGradient(0,0,0,h)
      shadow.addColorStop(0,'#241e1ab5');shadow.addColorStop(.22,'#27211a65')
      shadow.addColorStop(.36,'#29241800');shadow.addColorStop(.83,'#29241800')
      shadow.addColorStop(1,'#2e29226f');c.fillStyle=shadow;c.fillRect(0,0,w,h)
    }))
    b.kit.set(key,new T.MeshStandardMaterial({map,roughness:.92}))
  }
  strip(back+width/2,width,.045,key,0xffffff)
  if(fruit)for(const v of [back+2.41,back+width-2.41]){
    for(let i=0;i<20;i++){
      const p=point(along+i-9.5,v)
      b.block('base',p.x,p.y+.021,p.z,.986,.148,.18,i%3?0xb5afa3:0xc2bcb1,-angle)
    }
  }
}

export function koreanStalls(b:Batch,land:Ground,i:number,j:number){
  for(const row of rows){
    const {angle,count,width:w,depth:l,kind}=row
    const dx=Math.cos(angle),dz=Math.sin(angle)
    for(let k=0;k<count;k++){
      const offset=(kind==='cloth'?-k:k)*(w+.12)
      const x=row.x+dx*offset,z=row.z+dz*offset
      if(Math.floor(x/250)!==i||Math.floor(z/250)!==j)continue
      const X=(u:number,v:number)=>x+u*dx-v*dz
      const Z=(u:number,v:number)=>z+u*dz+v*dx
      // Sample the oriented footprint, not the enclosing circle: some
      // kiosks fit a narrow footway between a divided road and a shop.
      let high=-Infinity,low=Infinity,clear=true
      const n=Math.ceil(w/.6),m=Math.ceil(l/.6)
      for(let a=0;a<=n&&clear;a++)for(let h=0;h<=m;h++){
        const u=w*(a/n-.5),v=l*(h/m-.5),px=X(u,v),pz=Z(u,v)
        if(!land.plantingClear(px,pz,.05)){clear=false;break}
        const y=pavement(land,px,pz)
        high=Math.max(high,y);low=Math.min(low,y)
      }
      if(!clear||high-low>.75)continue
      if(!k&&(kind!=='fruit'||count===1))frontage(b,land,row)
      const base=high+.09,f=l/2,side=w/2
      const box=(u:number,y:number,v:number,width:number,height:number,depth:number,color:number,key='base')=>
        b.block(key,X(u,v),base+y,Z(u,v),width,height,depth,color,-angle)
      const tmp=new T.Object3D()
      const part=(g:T.BufferGeometry,key:string,u:number,y:number,v:number,width:number,height:number,depth:number,color:number,pitch=0)=>{
        tmp.position.set(X(u,v),base+y,Z(u,v));tmp.scale.set(width,height,depth)
        tmp.rotation.set(pitch,-angle,0,'YXZ');tmp.updateMatrix()
        b.add(g,key,tmp.matrix,color)
      }
      const cup=kind==='cup',cloth=kind==='cloth',bar=kind==='pocha',fruit=kind==='fruit'
      const index=fruit&&count===2?k+1:k
      const metal=0xadb2ad,red=0xac3029,ivory=0xe3d6bd
      const shade=cup?0x858982:bar?[0xb38a73,0x873527,0x2a544c][k]:
        cloth?[0xb52537,0x74473f,0xb6ac97][k]:index===1?0xc54b24:0xd22442
      const overhang=cup?.54:bar?1.95:cloth?1.64:1.38
      const front=f-overhang,rear=l-overhang
      const footing=base-low+.12
      box(0,-footing/2,0,w,footing,l,0x928b7f)
      box(0,1.22,-overhang/2,w-.08,2.44,rear,cup?metal:bar?0x717771:0x9f968b)
      part(signFace,shelves(b,kind),0,1.33,front+.016,w-.19,1.87,1,0xffffff)
      box(0,2.49,-overhang/2,w,.13,rear,bar?0x52728a:shade,'rubber')
      part(roof,'rubber',0,2.33,f-overhang/2,w,.055,overhang,shade,.28/overhang)
      box(0,2.106,f-.04,w,.18,.06,shade,'rubber')
      part(signFace,valance(b,kind,index),0,2.066,f-.005,w-.1,bar?.38:fruit?.21:.29,1,0xffffff)
      // A broad, soft pool under the fluorescent strips. The textured
      // additive pass keeps the pavers visible without a light per stall.
      const glow='Market counter glow'
      if(!b.kit.has(glow)&&typeof document!=='undefined'){
        const map=b.kit.keep(canvasMap(128,128,c=>{
          const g=c.createRadialGradient(64,64,0,64,64,64)
          g.addColorStop(0,'#ffd79ea8');g.addColorStop(.47,'#ffca8145');g.addColorStop(1,'#fca84400')
          c.fillStyle=g;c.fillRect(0,0,128,128)
        }))
        b.kit.set(glow,new T.MeshBasicMaterial({map,transparent:true,depthWrite:false,blending:T.AdditiveBlending}))
      }
      part(signFace,glow,0,.012,f,w*1.25,bar?3.45:2.8,1,0xa68767,-Math.PI/2)
      for(const s of [-1,1]){
        box(s*(side-.085),1.17,front+.065,.08,2.34,.09,metal,'steel')
        box(s*(side-.09),1.16,-f+.07,.11,2.32,.18,metal)
        box(s*w*.26,1.81,front+.135,w*.28,.047,.1,0xffcd85,'lamp')
        if(fruit||cloth){
          part(round,'strip',s*w*.27,1.865,f-.32,.135,.114,.135,0xffdd89)
          box(s*w*.27,2.055,f-.32,.023,.27,.023,0x514c45)
          part(signFace,glow,s*w*.27,1.865,f-.27,.78,.75,1,0xffdd9e)
        }
      }
      if(cup){
        // Slotted vents, inspection window, stainless counter, trays and
        // stacks of coated paper cups.
        box(0,1.45,-f-.005,w-.34,.52,.025,k%3===1?0x405152:0x747771)
        if(k%3!==1)for(let r=0;r<4;r++)box(0,1.28+r*.11,-f-.025,w-.42,.055,.05,metal)
        box(0,.49,front+.16,w-.12,.98,.3,0xa1412f)
        box(0,1,f-.25,w-.08,.065,.48,metal,'steel')
        for(let r=0;r<4;r++){
          box(-.9+.43*r,1.075,f-.26,.39,.09,.33,metal)
          box(-.9+.43*r,1.123,f-.26,.34,.018,.27,[0xb16b2d,0xe8d3a4,0x74984c,0xc14422][r])
        }
        for(let r=0;r<3;r++)part(cylinder,'base',.79+r*.18,1.19,f-.2,.15,.32,.15,ivory)
      }else if(bar){
        box(0,1.18,-f-.015,w-.45,.92,.03,0x47534f)
        for(let r=-2;r<=2;r++)box(r*1.17,1.18,-f-.035,.065,1,.05,metal)
        box(0,.42,front+.22,w-.22,.84,.4,0x8f4538)
        box(0,.87,front+.22,w-.18,.06,.47,0xb4a590)
        for(const u of [-1.86,0,1.86]){
          box(u,.36,f-.77,.11,.72,.11,0x41403d)
          part(cylinder,'paint',u,.74,f-.77,.92,.065,.92,k===0?0xab502d:0x807468)
          for(const s of [-1,1]){
            const seat=f-.61+s*.17
            for(const t of [-1,1])box(u+s*.65+t*.119,.2,seat,.055,.4,.23,red,'paint')
            part(cylinder,'paint',u+s*.65,.41,seat,.39,.092,.39,0xcf4533)
          }
          part(round,'base',u,.815,f-.8,.23,.09,.23,ivory)
          part(cylinder,'paint',u+.27,.86,f-.74,.084,.17,.084,0x497056)
          part(cylinder,'paint',u+.27,.98,f-.74,.04,.09,.04,0x497056)
          part(cylinder,'base',u+.27,.85,f-.74,.085,.085,.085,ivory)
        }
      }else if(cloth){
        const counter=.46
        box(0,counter/2,f-.63,w-.3,counter,1.16,0x7e7669)
        for(const h of [.08,.39])box(0,h,f-.036,w-.29,.034,.03,metal,'steel')
        for(let r=0;r<5;r++){
          const u=(r-2)*(w-.35)/5,t=(w-.45)/5
          for(let h=0;h<3+(k+r*3)%5;h++){
            const height=counter+.061+.122*h
            box(u,height,f-.65,t-.07,.116,1-.025*h,
              [0xcfc3ae,0x708596,0x967277,0xdddcd6,0xa7a79c][(h+r+k)%5],'rubber')
            box(u,height,f-.145-.0125*h,t-.1,.024,.018,ivory)
          }
        }
      }else{
        const rng=random(index*449+177)
        // Market cartons are stacked directly below the inclined display.
        // Leave one gap to reach the shop, next to the green harvest crates.
        const crates=index===2?[-1.03,.47,1.08]:[-1.17,-.59,0,.59,1.17]
        for(const [n,u] of crates.entries()){
          const green=index===2,level=.45+.075*((n+index)%4)
          const stock=green?0x306654:index===1?0x874139:0x897141
          const layers=green?2:3
          for(let j=0;j<layers;j++){
            const height=(j+.5)*level/layers
            box(u,height,f-.62,.54,level/layers-.012,1.03,green?stock:j%2?0xb59b71:0x81483d)
            box(u,height,f-.095,.53,.074,.023,j%2?stock:0xdaba7b)
            box(u,height,f-.08,.15,.051,.025,j%2?ivory:0xa33e28)
          }
          box(u,level+.074,f-.1,.56,.154,.035,stock)
          for(const s of [-1,1]){
            part(roof,'base',u+s*.267,level+.154,f-.63,.033,.175,1.08,stock,.16)
            box(u+s*.216,level+.069,f-.076,.036,.151,.018,stock)
          }
          part(roof,'base',u,level+.117,f-.62,.52,.03,1.06,0x382920,.16)
          // Compact squash, cucumbers, apples and mandarins. The individual
          // fruit are 8–14 cm across; stagger the rows and vary ripeness.
          const type=green?3+n%2:(n+index)%3
          const palette=[
            [0xb6271d,0xde4732,0xc33317],[0xe9911f,0xffb128,0xed7122],
            [0xb5bb67,0xdab953,0xe3cf79],[0x395735,0x687d3c,0x314f30],
            [0x467637,0x728944,0x3d6934]
          ][type]
          const nx=type===4?6:type===3?3:4,nz=type===4?4:type===3?5:7
          for(let a=0;a<nx;a++)for(let h=0;h<nz;h++){
            const px=u+((a+.5)/nx-.5)*.48+(rng()-.5)*.023
            const pz=((h+.5)/nz-.5)*.95+(rng()-.5)*.022
            const diameter=(.46/nx)*(.84+rng()*.21)
            const py=level+.133-pz*.16+diameter*.46
            part(produce,'rubber',px,py,f-.62+pz,diameter,diameter*(type===1?.86:1),
              type===4?.218:diameter*1.1,palette[Math.floor(rng()*3)],rng()*.37)
            if(type===3||type===0&&h%3===0)
              box(px,py+diameter*.53,f-.62+pz,.016,.031,.016,0x624929)
          }
          if(green)for(let t=0;t<8;t++)
            box(u-.196+t*.056,level+.078,f-.079,.028,.066,.013,0x203e32)
        }
        if(index===0){
          box(-.45,.99,f-.59,.045,1.98,.045,metal)
          part(parasol,'rubber',-.45,1.79,f-.59,1.72,.36,1.72,0xd1213a)
        }
      }
    }
  }
}
