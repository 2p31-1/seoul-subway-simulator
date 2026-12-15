// AREX 1000 express, 1101/1801. The orange livery, cutaway skirt and
// exposed coupler follow the 1101 three-quarter view published at
// https://www.klook.com/ja/blog/how-to-ride-arex-south-korea/
// The front cutlines and glass proportions were estimated on the older
// blue 1801 in https://2427junction.com/koreaseoularex1000.html
// https://2427junction.com/61a-51002.jpg
// Side logo scale and roof transition estimated from the river crossing:
// https://www.expedia.com/Incheon-Yeongjong-Dong.dx6337939
// Dimensions other than the fleet envelope are photographic estimates.
import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {placard} from '../printing.ts'
import {
  alloy,chrome,clamp,desk,flatAt,glyph,ink,led,light,mix,paint,pane,rounded,rubber,
  sideAt,sides,sticker,trim,type CoachMesh,type Finish,type Surface,type V
} from '../geometry.ts'

const orange=0xff8d0c,blue=0x0754ba,ivory=0xf5f7f5,mask=0x101621,seal=0x0a1018
const ribbons=[1.302,1.432,1.562]

/** The open centre of the nose continues into a deep recess. The coupler
 * and its lower terminal box stand clear of the face of the skirt. */
function pocket(m:CoachMesh,F:Surface,front:number) {
  const rim=rounded(0,.745,1.44,.648,.101,5)
  const inside=flatAt(front+.026)
  const lip=rim.map(([x,y])=>F(x,y))
  m.ring(paint,orange,F,0,.745,1.49,.698,.001,.025,F,.101)
  m.loft(trim,0x5d4735,lip,rim.map(([x,y])=>inside(x,y)),true)
  m.fill(rubber,0x11151a,inside,rim)
  const z=F(0,.841)[2]-.096
  const length=front-z
  m.box(trim,0x454447,[0,.821,z+length/2],[.298,.197,length])
  m.box(trim,0x302f2e,[0,.566,z+length/2],[.313,.116,length])
  m.housing(alloy,0x54565a,[0,.833,z+.081],[.343,.326,.166],.042)
  m.housing(trim,0x353638,[0,.548,z+.033],[.354,.158,.214],.026)
  m.round(rubber,0x17191c,flatAt(z-.005),0,.83,.27,.256,.035)
  m.rod(alloy,0x79756e,[-.072,.819,z],[.012,.813,z-.177],.077,10,.026)
  m.rod(rubber,0x121618,[.069,.834,z],[.069,.834,z-.015],.045,10)
  if(m.distant)return
  m.ring(chrome,0x959286,flatAt(z-.008),0,.83,.269,.256,.041,.015)
  m.round(rubber,0x171b1d,flatAt(z-.076),0,.553,.291,.108,.021)
  for(const side of sides){
    for(const h of [.706,.957])m.rod(alloy,0xa6a498,[side*.137,h,z],[side*.137,h,z-.012],.013,6)
    for(const h of [.652,.879]){
      m.rod(trim,0x47484a,[side*.488,h,front],[side*.488,h,front-.161],.088,12)
      m.rod(rubber,0x242426,[side*.488,h,front-.163],[side*.488,h,front-.172],.061,12)
    }
    m.tube(rubber,0x1a1d1e,[[side*.126,.619,z+.112],[side*.228,.535,z+.16],
      [side*.407,.486,z+.373],[side*.49,.513,front-.33],[side*.49,.641,front-.151]],.022)
    m.box(alloy,0xa18b64,[side*.104,.551,z-.081],[.056,.018,.014])
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean) {
  const {half,front,eave}=g
  const cap=(x:number)=>eave+(f.height-eave)*Math.max(0,1-(x/half)**2)**.29
  // A nearly upright lower skirt, raked upper moulding and a tightly
  // rounded return into the side wall. All trim follows the same surface.
  const at=(depth=0):Surface=>(x,y)=>{
    const q=Math.abs(x)/half
    const z=front-1.05+.122*Math.max(0,1.06-y)**2+.201*Math.max(0,y-1.58)**2
    const rise=clamp((y-3.29)/(cap(x)-3.29))
    const bend=.151*q*q+.849*(1-Math.sqrt(Math.max(0,1-q**8)))
    return [x,y,mix(mix(z,front,rise*rise),front,bend)-depth]
  }
  const F=at()
  const n=m.distant?8:16
  const strip=(mat:Finish,color:number,bottom:number,top:number,
      a:(y:number)=>number,b:(y:number)=>number,nu:number,nv:number,depth=0)=>{
    const S=at(depth)
    m.patch(mat,color,(u,v)=>{
      const y=mix(bottom,top,v)
      return S(mix(a(y),b(y),u),y)
    },nu,nv)
  }
  const all=(lo:number,hi:number,steps=2)=>strip(paint,orange,lo,hi,()=>-half,()=>half,2*n,steps)
  const sill=2.006,head=3.064
  // The glazed mask has a deep U at the bottom. Only the opening between
  // sill and header is transparent, with a single uninterrupted pane.
  const outline=(y:number)=>1.165*Math.sqrt(Math.max(.0001,1-(1-clamp((y-1.635)/1.789))**3.23))
  const glass=(y:number)=>outline(y)-.031
  const heel=(x:number)=>.234+.139*(x/half)**6
  m.patch(paint,orange,(u,v)=>{
    const x=half*(2*u-1)
    return F(x,mix(heel(x),.396,v))
  },2*n,2)
  for(const d of sides)strip(paint,orange,.396,1.094,()=>d*.745,()=>d*half,n,3)
  pocket(m,F,front)
  all(1.094,sill,7)
  strip(paint,mask,1.635,sill,y=>-outline(y),outline,2*n,10,.007)
  strip(pane,0x263e51,sill,head,y=>-glass(y),glass,2*n,9)
  for(const d of sides){
    strip(paint,orange,sill,head,y=>d*outline(y),()=>d*half,n,9)
    strip(rubber,seal,sill,head,y=>d*glass(y),y=>d*outline(y),2,9,.008)
    const S=at(.012)
    // A hairline hatch on the left as seen from the platform.
    if(d>0&&!m.distant){
      const corner=F(.557,1.201)
      m.tube(rubber,0x754321,[S(.557,1.994),S(.557,1.715),S(.557,1.415),
        [.557,1.201,corner[2]-.012],S(.832,1.201),S(1.16,1.201)],.004)
    }
    // The lower skirt curls up before the leading bogie.
    m.quad(paint,orange,[d*half,heel(half),front],[d*half,.432,front+.44],
      [d*half,f.floor-.225,front+.993],[d*half,f.floor-.225,front])
    if(!m.distant){
      // Return the A-pillar lining into the cab. Mask the back of the
      // orange skin, leaving the full glass aperture clear.
      const inside=at(-.055)
      m.patch(desk,0x616368,(u,v)=>{
        const y=mix(sill-.33,head+.29,v)
        return inside(d*mix(outline(clamp(y,sill,head)),half-.105,u),y)
      },n,16)
      m.patch(desk,0x5a5c62,(u,v)=>{
        const y=mix(sill-.33,head+.29,v),x=d*(half-.105)
        return [x,y,mix(inside(x,y)[2],front+.016,u)]
      },1,16)
      m.patch(rubber,0x191d21,(u,v)=>{
        const y=mix(sill,head,v)
        return at(-.055*u)(d*outline(y),y)
      },1,9)
    }
  }
  for(const y of [sill,head])strip(rubber,seal,y-.019,y+.019,q=>-outline(q),outline,2*n,1,.012)
  // Segmented crown meets the profile used by the shared roof.
  for(const [a,b,mat] of [[-half,-1.165,orange],[-1.165,1.165,mask],[1.165,half,orange]]){
    m.patch(paint,mat,(u,v)=>{
      const x=mix(a,b,u)
      return F(x,mix(head,cap(x),v))
    },n,7)
  }
  // Stop at the two tangent points with triangles, where the sill and
  // the rear edge of its underside meet.
  for(let j=-n;j<n;j++){
    const a=j*half/n,b=(j+1)*half/n
    const p=F(a,heel(a)),q=F(b,heel(b))
    const r:V=[b,heel(b),front],s:V=[a,heel(a),front]
    if(j===-n)m.quad(trim,0x4a392d,p,q,r,r)
    else if(j===n-1)m.quad(trim,0x4a392d,p,q,s,s)
    else m.quad(trim,0x4a392d,p,q,r,s)
  }
  // Three pinstripes rising towards the sides.
  for(const h of ribbons)m.patch(paint,ivory,(u,v)=>{
    const x=(2*u-1)*half
    return at(.014)(x,h-.041*(1-(x/half)**2)**4+.05*v)
  },2*n,1)
  for(const d of sides){
    const lens=(width:number,height:number,y:number,x:number,lift:number,color:number,mat:Finish)=>{
      m.round(mat,color,at(lift),d*x,y,width,height,Math.min(width,height)*.49,4)
    }
    // Swept-back dual optical pocket with an upper white projector
    // and a separate low horizontal red marker in the same housing.
    const form=(u:number,v:number,lift:number):V=>{
      const inner=.644+.015*v+.218*v*v
      const outer=.923+.193*v+.014*Math.sin(Math.PI*v)
      return at(lift)(d*mix(inner,outer,u),1.424+.465*v+.025*u)
    }
    for(const [margin,lift,color] of [[0,.022,0x151923],[.04,.027,0x404453],[.078,.033,0x1b202a]]){
      m.patch(trim,color,(u,v)=>form(mix(margin,1-margin,u),mix(margin*.62,1-margin*.62,v),lift),5,6)
    }
    lens(.214,.209,1.757,.939,.046,0x92979e,chrome)
    lens(.183,.179,1.757,.939,.052,0x393c44,rubber)
    lens(.152,.146,1.757,.939,.058,rear?0x6e7880:0xfff4d4,rear?trim:led)
    m.round(chrome,0x939193,at(.042),d*.787,1.538,.246,.128,.029,3)
    m.round(rear?light:trim,rear?0xff2431:0x60202c,at(.051),d*.787,1.538,.209,.091,.023,3)
    if(!m.distant){
      m.ring(chrome,0xdbd1b9,at(.065),d*.939,1.757,.159,.153,.076,.008)
      for(const s of [-1,0,1])m.box(trim,0x632332,at(.054)(d*(.787+.044*s),1.538),[.005,.074,.003])
    }
  }
  // Dished logo, route indicator and bare-metal end number plates.
  const label=(key:string,x:number,y:number,w:number,h:number,depth:number,mat:Finish)=>{
    const [u,v,uw,vh]=placard[key],S=at(depth),steps=m.distant?4:12
    for(let i=0;i<steps;i++){
      const l=x+w*(.5-i/steps),r=l-w/steps
      m.card(mat,[u+uw*i/steps,v,uw/steps,vh],S(l,y+h/2),S(r,y+h/2),S(r,y-h/2),S(l,y-h/2))
    }
  }
  strip(trim,0x444955,3.102,3.461,()=>-.846,()=>.846,n,5,.011)
  strip(rubber,0x171c24,3.119,3.443,()=>-.828,()=>.828,n,5,.017)
  label('destination',0,3.282,1.614,.289,.048,ink)
  label('operator',0,1.798,.724,.188,.027,sticker)
  label(rear?'tailNumber':'number',-.892,1.167,.441,.129,.023,sticker)
  // A single windscreen wiper rests high on the left of the glass when
  // viewed from outside. Park it away from the driver's central sight line.
  const arm=at(.045)
  m.rod(trim,0x292b32,at(.009)(-.28,1.95),arm(-.28,1.95),.047,10)
  m.tube(rubber,0x15191f,[arm(-.28,1.95),arm(.031,2.227),arm(.316,2.463)],.015)
  m.tube(trim,0x383a42,[arm(-.24,1.931),arm(.056,2.179),arm(.348,2.452)],.009)
  m.tube(rubber,0x17191c,[arm(.069,2.123),arm(.316,2.463),arm(.513,2.794)],.012)
  // Bridge the 1 m extension to the existing cab and avoid a visible gap
  // below the windscreen when looking down along the console.
  m.patch(desk,0x272a30,(u,v)=>{
    const x=(2*u-1)*1.354
    return [x,mix(sill-.023,1.958,v),mix(F(x,sill)[2]+.006,front+.019,v)]
  },2*n,1)
  m.sheet(desk,0x272a30,flatAt(front+.009),-1.354,.927,1.354,1.958)
}

/** The same side coordinates are used on fixed pockets and moving leaves.
 * Never span the glazing, including when a door slides beneath its pocket. */
export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,cab=false){
  const sign=Math.sign(x),door=Math.abs(x)<f.width/2-.01
  const opening=!door&&f.doors.some(z=>Math.abs((z0+z1)*.5-z)<.01)
  const floor=f.floor
  const low=door?floor+.014:floor-.224
  const high=opening?floor-.003:floor+.812
  const S=(offset:number)=>sideAt(x+sign*offset)
  const split=(z:number)=>cab?1.01+.69*(z+7.83):high
  const line=(a:number,b:number)=>{
    // Split exactly at both intersections; a panel may run the full
    // twelve metres between doors, or only half a sliding leaf.
    const P=S(.004)
    const lower=clamp((a-1.01)/.69-7.83,z0,z1),upper=clamp((b-1.01)/.69-7.83,z0,z1)
    if(!cab||z0>=upper){m.sheet(paint,blue,P,z0,a,z1,b);return}
    if(lower>z0)m.sheet(paint,orange,P,z0,a,lower,b)
    if(upper>lower){
      const left=clamp(split(lower),a,b),right=clamp(split(upper),a,b)
      m.quad(paint,blue,P(lower,a),P(upper,a),P(upper,right),P(lower,left))
      m.quad(paint,orange,P(lower,left),P(upper,right),P(upper,b),P(lower,b))
    }
    if(z1>upper)m.sheet(paint,blue,P,upper,a,z1,b)
  }
  line(low,high)
  const top=door?floor+1.58:opening?floor+1.876:floor+1.741
  const end=door?floor+1.859:f.height-.252
  if(top<end){
    const P=S(.004)
    const crest=(z:number)=>{
      if(door)return cab&&z0<0?top:end
      if(!cab)return end
      const rise=clamp((z+6.07)/3.02)
      const taper=clamp((z+3.05)/6.8)
      return Math.max(top,2.89+.51*(1-(1-rise)**2)+.098*taper)
    }
    const cuts=cab?[z0,...[-6.07,-5.31,-4.57,-3.81,-3.05,3.75].filter(z=>z>z0&&z<z1),z1]:[z0,z1]
    for(let j=1;j<cuts.length;j++){
      const a=cuts[j-1],b=cuts[j]
      const p=crest(a),q=crest(b)
      if(p>top||q>top)m.quad(paint,ivory,P(a,top),P(b,top),P(b,q),P(a,p))
      if(p<end||q<end)m.quad(paint,orange,P(a,p),P(b,q),P(b,end),P(a,end))
    }
  }
  if(opening)return
  const ad=z0<0&&z1>0
  const ribbon=S(.007)
  for(const h of ribbons){
    if(ad){
      m.sheet(paint,ivory,ribbon,z0,h,-2.25,h+.05)
      m.sheet(paint,ivory,ribbon,2.25,h,z1,h+.05)
    }else m.sheet(paint,ivory,ribbon,z0,h,z1,h+.05)
  }
  if(ad)m.sticker(glyph,placard.service,S(.009),0,1.453,-sign*4.36,.516)
}
