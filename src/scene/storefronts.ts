import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import {canvasMap,type LightMode,type Surfaces} from './materials.ts'
import {pavement} from './seoul-landmarks.ts'
import {onStreet} from './street-finish.ts'
import type {SeoulLand} from './seoul-land.ts'
import type {SeoulBlock} from './seoul-facades.ts'

// © OpenStreetMap contributors, Geofabrik Korea extract (ODbL 1.0).
// Ground-level shop=convenience nodes matched inside low-rise footprints
// within 220 m of surface sections. Edges and offsets are estimates from
// the nearest clear road frontage. No random substitution on other blocks.
// Brand indices are GS25, CU, 7-Eleven and emart24 respectively.
type Brand=0|1|2|3
type Shop=[x:number,z:number,brand:Brand,edge:number,offset:number,node:number]
export const shops:Shop[]=[
  [-42661,8167,1,1,9,14098684032],[-26661,16400,1,0,-6,7916403885],[-26603,16071,2,2,0,11205652491],
  [-26512,11329,1,0,1,4430414724],[-26112,11418,2,0,-4,4432237893],[-25118,11364,0,0,-9,2874031043],
  [-22822,8328,0,3,0,4520093260],[-22739,8274,1,2,0,4520093269],[-21117,23604,0,3,0,12686152037],
  [-21064,23641,3,3,0,12686045037],[-21000,23671,3,2,-1,12686143474],[-20755,8546,0,1,2,12768340370],
  [-19911,8893,1,1,0,12133371169],[-19902,8763,0,1,3,12133410945],[-19822,8786,2,0,1,12133381094],
  [-14963,8969,1,0,-6,4631389335],[-14768,8889,1,3,0,6269451124],[-13560,8090,0,3,0,13911614711],
  [-12626,27529,3,0,14,8123964117],[-12445,27592,2,1,3,8088182319],[-10844,30528,3,0,-2,10788313291],
  [-10360,8183,1,3,-5,6884077968],[-9608,-4169,0,3,0,11158751496],[-7922,11124,2,2,-26,13269650802],
  [-7846,-2224,1,0,-1,13911615369],[-7791,6700,2,2,-4,13911614661],[-7370,7781,1,2,3,13911615243],
  [-6733,9102,2,1,0,13091179634],[-5828,5385,1,0,0,14423778248],[-5811,1871,2,3,0,12172303605],
  [-5798,-232,1,1,0,13911615141],[-5549,1885,0,2,1,13911615085],[-5004,165,2,0,0,13911612605],
  [-4822,54,0,1,0,13911615125],[-4793,178,0,0,-2,6434867088],[-4651,-63,0,2,1,5193873021],
  [-4578,6015,0,0,0,4826201923],[-4497,436,0,2,2,5836107743],[-4153,389,0,2,-6,4427725288],
  [-3614,856,3,0,-1,13204403887],[-3504,831,2,1,0,13229977766],[-3100,21578,0,0,0,13092555773],
  [-3083,5900,0,2,-2,6451244592],[-566,2299,0,1,0,12850217027],[-429,858,2,2,-1,5968463890],
  [-427,2616,1,1,6,8493489283],[364,29844,0,2,-7,12804549697],[454,7981,1,2,3,12816429067],
  [1147,5035,0,2,-1,12850216844],[5181,1521,0,2,2,13911616178],[5457,128,1,3,1,13911616171],
  [5630,-18841,1,2,4,13150145825],[5745,1979,1,3,0,13911616127],[5750,1054,2,3,0,13911612616],
  [5773,-18510,0,0,2,13159361468],[5778,-18239,0,0,6,8670750764],[5784,-17909,1,0,-4,8333771359],
  [5802,-18848,0,0,-1,13325815183],[5816,-18584,1,1,0,13158480956],[5828,-18972,2,0,1,13325812862],
  [5834,2090,3,0,-9,13911616111],[5838,-18903,1,3,4,13342324662],[5876,-13496,2,0,-1,13911615524],
  [5908,-11359,2,2,1,13911615605],[5984,-9843,0,2,-3,13911615629],[5987,-17757,2,1,2,2952531144],
  [5996,-17091,2,0,1,13241136493],[6078,-17499,2,3,-2,9025841759],[6083,-19459,0,2,6,12998614808],
  [6110,-18794,3,1,0,13190701669],[6113,-1707,1,0,-3,10121665515],[6143,-16693,1,0,5,12466395110],
  [6162,-17592,0,0,3,13255480328],[6163,-18440,0,1,1,13451686421],[6169,-18321,3,3,-3,13190666359],
  [6221,-25171,2,0,1,10127848612],[6293,-17691,0,0,0,9027892505],[6294,-17790,1,2,15,2952531147],
  [6307,-9691,1,1,0,13911615571],[6601,-1894,1,2,0,13911614583],[7158,2451,1,0,4,7494129013],
  [7189,-2536,1,3,0,10286224308],[7338,-2606,2,2,3,2246875399],[7411,-10091,0,2,-1,13911615401],
  [7428,-31172,3,0,-6,11733892392],[7452,-31217,1,3,0,14000127564],[7519,-3172,0,1,-3,13011666103],
  [7579,-20199,1,0,-16,6701160130],[7654,-5622,0,3,0,1795190691],[7654,-5181,3,0,0,13589066141],
  [7690,-5279,1,0,-2,13589066038],[7701,-3137,1,1,-10,9776217529],[7717,-5228,0,3,1,11042953897],
  [7759,-4550,2,1,0,13016709397],[7764,2629,1,2,-2,13911616069],[7780,-5565,3,3,0,13009430715],
  [7820,-5476,1,0,0,13009430571],[7951,2761,2,0,-1,13911612559],[8023,-20549,0,0,8,10956482824],
  [8069,2939,2,0,3,13911615978],[8150,2919,1,1,3,13911616085],[8323,-3167,3,0,-1,13911614840],
  [8353,-3253,1,2,5,10013753922],[8544,3069,0,3,-5,11365610922],[9191,3255,1,2,-1,13911616001],
  [9335,3046,2,2,-1,3731383525],[9368,3293,1,1,0,10829592351],[9462,-3263,2,1,0,13118183139],
  [9525,-3409,0,0,-1,13911612936],[9628,-19653,1,1,-1,10950822163],[9634,-18588,0,3,1,4629402046],
  [9987,-3793,1,1,0,9760987640],[10249,-4027,0,1,0,9701489390],[10360,-3706,0,3,0,8148136717],
  [10892,-5498,1,2,2,13911615899],[11307,-4586,0,3,-1,11040279126],[20203,-2288,1,3,0,10252724309],
  [20277,-2505,0,1,0,13418874394],[20445,-2381,2,0,0,10261832612],[32405,23648,0,2,9,12536249283],
  [45562,8220,0,3,0,9598705611],[45717,8434,1,0,5,9598822639],[45788,8384,2,2,5,9934984444],
  [47422,-27614,2,2,0,11483938042],[47446,-27951,2,0,0,11490255755]
]
const locations=new Map(shops.map(p=>[p[0]*262144+p[1],p]))
type Site={x:number,z:number,angle:number,width:number,brand:Brand}
export function storefrontSite(row:SeoulBlock,height:number):Site|undefined{
  const [x,z,w,l,yaw,,use,floors,,ring]=row
  const shop=locations.get(x*262144+z)
  if(!shop||use===1||use===3||ring||height<4.5||height>26||(floors??0)>7)return
  const [,,brand,edge,offset]=shop
  const angle=yaw*.001+(edge-2)*Math.PI/2,dx=Math.cos(angle),dz=Math.sin(angle)
  const length=edge%2?l:w,depth=edge%2?w:l,width=Math.min(10.6,length-1)
  if(width<7||depth<6||Math.abs(offset)+width/2>=length/2)return
  return {x:x+dx*offset-dz*depth/2,z:z+dz*offset+dx*depth/2,angle,width,brand}
}

// Shopfront photo references. All lettering, posters and goods are drawn here.
// GS25 https://www.fnnews.com/news/202308150501040933
// CU https://www.mk.co.kr/en/business/11011929
// 7-Eleven https://www.koreanwonexchange.jp/exchange/wowpass/407/
// emart24 https://www.seoulnavi.com/shop/3266/
const panels=[0x2d3037,0x663589,0x303738,0x494b52]
const accents=[0x38c6e3,0xaadc23,0xe8492d,0xffaf16]
const sheet=new WeakMap<Surfaces,T.Texture>()
function graphics(c:CanvasRenderingContext2D){
  const rand=random(18279)
  const rect=(x:number,y:number,w:number,h:number,col:string)=>{
    c.fillStyle=col;c.fillRect(x,y,w,h)
  }
  const label=(x:number,y:number,size:number,col:string,text:string,width:number)=>{
    c.font='900 '+size+'px Arial, Seoul, sans-serif'
    c.fillStyle=col;c.textAlign='center';c.textBaseline='middle'
    c.fillText(text,x,y,width)
  }
  const pill=(x:number,y:number,w:number,h:number,color:string)=>{
    c.fillStyle=color;c.beginPath();c.roundRect(x,y,w,h,h*.5);c.fill()
  }
  const white='#f9ffff',cyan='#59d4ee',lime='#b2e51c',gold='#ffb41c'
  for(let i=0;i<4;i++){
    c.save();c.translate(0,i*96)
    rect(0,0,1024,96,['#282b31','#692b90','#292f31','#43464d'][i])
    c.shadowColor='#15151a';c.shadowBlur=3;c.shadowOffsetY=3
    if(i===0){
      for(const x of [38,615]){
        rect(x,20,252,16,cyan);rect(x===38?x:x+236,20,16,54,cyan)
      }
      label(403,52,83,white,'GS',102);label(499,52,83,cyan,'25',91)
      label(964,32,40,white,'GS',80);label(964,68,42,cyan,'25',80)
    }else if(i===1){
      pill(22,23,177,52,lime);pill(350,25,535,48,lime)
      label(110,51,29,'#572784','Nice to',141);label(273,52,79,white,'CU',108)
      pill(918,16,94,63,white);label(965,50,47,'#6e2387','CU',81)
    }else if(i===2){
      for(const x of [15,680,921]){
        for(const [i,col] of ['#ff8625','#009b68','#eb3227'].entries())rect(x,12+i*27,x===921?86:208,18,col)
      }
      label(450,53,77,white,'7-ELEVEN',343)
      rect(944,6,43,84,white);label(965,47,88,'#f54d22','7',47)
    }else{
      label(408,53,80,white,'mart',144);label(315,53,83,gold,'e',42);label(522,53,81,gold,'24',82)
      label(745,51,22,white,'이마트24 편의점',184)
      label(964,33,43,gold,'e',72);label(964,68,47,gold,'24',79)
    }
    c.restore()
  }

  const wrapper=['#b52a1b','#49976e','#155c92','#df911d','#ebdcca','#af5130','#daca41','#557f92','#b2cc5a']
  // Sparse highlights, label bands and price tickets still read at a distance.
  const rack=(x:number,y:number,w:number,h:number,count:number,cold:boolean)=>{
    rect(x,y,w,h,'#2b3436')
    const pitch=h/count
    for(let row=0;row<count;row++){
      const floor=y+(row+1)*pitch
      let col=x+4
      while(col<x+w-9){
        const width=Math.min(x+w-3-col,(.19+rand()*.21)*pitch)
        const tint=wrapper[rand()*wrapper.length|0]
        const tall=pitch*(.52+rand()*.26)
        for(let k=0;k<1+rand()*3&&col+width<=x+w-2;k++){
          rect(col,floor-tall-4,width-1,tall,tint)
          if(cold)rect(col+width*.24,floor-tall-7,width*.5,4,'#d9e6ed')
          rect(col+1,floor-tall*.63-4,width-2,tall*.24,rand()<.68?'#fbf1cfb0':'#1b273a9c')
          rect(col+1,floor-tall-3,1.3,tall*.8,'#ffffff68')
          col+=width
        }
      }
      rect(x,floor-4,w,3,'#a4afae')
      for(let i=6;i<w-10;i+=19)rect(x+i,floor-4,8,3,'#ffdd62')
    }
    if(cold){
      rect(x,y,2,h,'#e0ebe9')
      rect(x+3,y,w-6,4,'#f6ffff')
      rect(x+3,y+4,w-5,h-5,'#9ee3ff28')
    }
  }
  // Back wall, refrigerator doors, central aisle and reflected light strips.
  rect(0,384,1024,276,'#a4abac')
  for(let j=0;j<4;j++){
    for(let i=0;i<7;i++){
      const x=600+(i-4)*180*(1-.16*j)
      rect(x,391+j*16,116-j*16,6-j,'#f8ffff')
    }
  }
  for(let j=0;j<15;j++)rack(j*69,451,68,163,6,true)
  rect(0,614,1024,46,'#9a9184')
  for(let j=0;j<8;j++)rect(12+j*134,625,76,9,'#d4d9c744')
  for(let i=0;i<2;i++)rack(3+i*512,664,506,211,5,i===1)
  for(const [i,title] of ['1+1','2+1','커피','택배'].entries()){
    const x=i*148+3
    rect(x,884,141,138,white)
    rect(x+4,888,133,68,['#ad2c2b','#24506e','#603725','#24705d'][i])
    label(x+69,925,53,white,title,116)
    label(x+69,990,24,'#223341',['행사 상품','이달의 추천','갓 내린 커피','접수 가능'][i],118)
  }
}

function material(kit:Surfaces,mode:LightMode){
  const key='Convenience stores '+mode
  if(kit.has(key))return key
  let map=sheet.get(kit)
  if(!map){map=kit.keep(canvasMap(1024,1024,graphics));sheet.set(kit,map)}
  return kit.set(key,new T.MeshStandardMaterial({map,roughness:.62,emissiveMap:map,
    emissive:0xffffff,emissiveIntensity:mode==='night'?1.38:mode==='dusk'?.96:.31}))
}

const awning=new T.BoxGeometry(),pool=new T.PlaneGeometry()
type Patch=[x:number,y:number,w:number,h:number]
// One indexed draw for all illustrated surfaces on a streamed block. The
// frames, glass and lamps use the existing instanced city materials.
export class Storefronts{
  private p:number[]=[]
  private uv:number[]=[]
  private idx:number[]=[]
  private geometry?:T.BufferGeometry
  private key=''
  add(b:Batch,s:Site,ceiling:number,land:SeoulLand,mode:LightMode){
    const {x,z,angle,width:w,brand}=s,dx=Math.cos(angle),dz=Math.sin(angle)
    if(land.onTrack(x,z,w+1,4,angle)||land.water(x,z))return false
    const X=(u:number,v:number)=>x+dx*u-dz*v,Z=(u:number,v:number)=>z+dz*u+dx*v
    const grades:number[]=[]
    for(const u of [-w*.5,0,w*.5]){
      // The projecting sign reaches 1.855 m from the façade.
      if(onStreet(b.kit,X(u,1.86),Z(u,1.86),.12))return false
      for(const v of [0,1.86])grades.push(pavement(land,X(u,v),Z(u,v)))
    }
    const high=Math.max(...grades),low=Math.min(...grades),y=high+.12
    const h=Math.min(3.77,ceiling-y)
    if(high-low>.59||h<2.74)return false
    this.key=material(b.kit,mode)
    const box=(key:string,u:number,v:number,t:number,width:number,depth:number,height:number,color:number)=>
      b.block(key,X(u,v),y+t,Z(u,v),width,height,depth,color,-angle)
    const panel=(u:number,v:number,t:number,width:number,height:number,[a,r,c,d]:Patch,turn=0)=>{
      const index=this.p.length/3
      const centerX=X(u,v),centerZ=Z(u,v),e=Math.cos(angle+turn),f=Math.sin(angle+turn)
      for(const q of [-1,1])for(const k of [-1,1]){
        this.p.push(centerX+e*k*width*.5,y+t+q*height*.5,centerZ+f*k*width*.5)
        this.uv.push((a+(k<0?1:c-1))/1024,1-(r+(q>0?1:d-1))/1024)
      }
      this.idx.push(index,index+1,index+2,index+1,index+3,index+2)
    }
    const shell=panels[brand],trim=accents[brand],frame=0x343b40
    const lintel=h-.79,half=w*.5
    // Raised skirt follows the high corner and extends into the low one.
    const depth=y-low+.18
    box('base',0,.76,-depth*.5,w+.06,1.56,depth,0x96938f)
    box('base',0,.61,.02,w,1.22,.04,0xbebdb3)
    panel(0,.045,lintel*.5,w-.12,lintel,[1,385,1021,274])
    // Real depth between refrigerated wall, freestanding gondolas and glass.
    const door=w*[.17,-.13,-.06,.11][brand],opening=1.68
    for(const side of [-1,1]){
      const end=door+side*opening*.5
      const span=half-side*end-.29,mid=end+side*(span*.5+.09)
      const rackHeight=span>4?1.23:1.62
      box('base',mid,.39,rackHeight*.5,span,.43,rackHeight,frame)
      const bays=Math.max(1,Math.round(span/3.06))
      for(let i=0;i<bays;i++){
        const center=mid+span*((i+.5)/bays-.5)
        const drinks=(brand+i+(side>0?1:0))%2
        panel(center,.615,rackHeight*.5,span/bays-.04,rackHeight-.04,[3+512*drinks,665,506,209])
      }
      for(let i=0;i<=5;i++)box('base',mid,.63,i*rackHeight/5,span,.097,.024,0x96958c)
      box('base',side*(half-.1),.45,lintel*.5,.22,.91,lintel,brand===2?trim:shell)
      box('base',end,.84,lintel*.5,.086,.14,lintel,brand===3?trim:frame)
      const count=Math.ceil(span/1.46)
      for(let i=1;i<count;i++)box('base',end+side*i*span/count,.835,lintel*.5,.041,.085,lintel,frame)
      box('glass',mid,.791,lintel*.5,span+.08,.013,lintel-.07,0x99b8c0)
      box('base',mid,.86,.12,span+.1,.1,.23,frame)
      box('base',mid,.85,lintel-.25,span+.1,.08,.055,frame)
      panel(end+side*.49,.862,.86,.58,.62,[3+(side<0?brand:(brand+2)%4)*148,884,141,138])
    }
    box('glass',door,.713,lintel*.5,opening-.04,.018,lintel,0xc4e4e7)
    box('base',door,.752,lintel*.5,.046,.058,lintel,frame)
    for(const side of [-1,1]){
      box('steel',door+side*.106,.805,1.05,.029,.057,.62,0xafbcbe)
      box('paint',door+side*.43,.764,1.29,.71,.016,.085,trim)
    }
    // Fascia, canopy, underside lighting and double-faced projecting sign.
    box('base',0,.55,h-.395,w,1.12,.79,shell)
    panel(0,1.124,h-.395,w-.1,.767,[3,brand*96+2,900,92])
    box('base',0,1.23,lintel-.052,w+.06,.62,.1,brand===1?shell:frame)
    box('paint',0,1.55,lintel-.076,w+.06,.04,.084,trim)
    box('light',0,1.28,lintel-.108,w*.91,.073,.025,mode==='day'?0xfff5db:0xfffcea)
    if(brand===1){
      const rotation=new T.Quaternion().setFromEuler(new T.Euler(.51,-angle,0,'YXZ'))
      const centre=new T.Vector3(X(door,1.16),y+lintel-.21,Z(door,1.16))
      b.add(awning,'base',new T.Matrix4().compose(centre,rotation,new T.Vector3(opening+.44,.09,1.21)),0x813d85)
      box('base',door,1.68,lintel-.53,opening+.44,.06,.16,0x79357b)
    }
    const sign=-half+.55
    box('base',sign,1.47,h-.52,.145,.77,.76,shell)
    for(const side of [-1,1])panel(sign+.077*side,1.47,h-.52,.713,.713,[912,brand*96+1,105,94],-side*Math.PI*.5)
    if(mode!=='day'){
      const key='Shop entrance '+mode
      if(!b.kit.has(key)){
        const map=b.kit.material('shadow').map
        b.kit.set(key,new T.MeshBasicMaterial({map,transparent:true,opacity:mode==='night'?.34:.14,
          blending:T.AdditiveBlending,depthWrite:false}))
      }
      // Sample the visible terrain, not the height at the building's centre.
      const ground=(u:number,v:number)=>pavement(land,X(u,v),Z(u,v))
      const sx=ground(w*.5,1.8)-ground(-w*.5,1.8),sz=ground(0,4.8)-ground(0,-1.2)
      const floor=new T.Matrix4().set(dx*w,dz*6,0,X(0,1.8),sx,-sz,1,ground(0,1.8)+.055,dz*w,-dx*6,0,Z(0,1.8),0,0,0,1)
      b.add(pool,key,floor,0xffeec4)
    }
    return true
  }
  finish(b:Batch){
    if(!this.idx.length)return
    const g=this.geometry=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(this.p,3))
    g.setAttribute('uv',new T.Float32BufferAttribute(this.uv,2))
    g.setIndex(this.idx);g.computeVertexNormals();g.computeBoundingSphere()
    b.group.add(new T.Mesh(g,b.kit.material(this.key)))
    this.p=[];this.uv=[];this.idx=[]
  }
  dispose(){this.geometry?.dispose()}
}
