import type { TrainSpec } from './fleet'
import type { CarSpace } from './shell'
import { CoachMesh, alloy, chrome, darkGlyph, glyph, ink, light, mix, paint, pane, rail, rubber, sides, trim, type Finish, type Surface, type V } from './geometry'
import {placard} from './printing'

export const openEnd=(code:string)=>code==='Kj'||code==='Kn'||code==='Kk'

/** End elevations sampled from VAL 208, K-AGT and ART Mk II photographs.
 * Each section gives the height, outer mask, inner gasket and open glass
 * half-widths. Each width is relative to the local body, not a shared cab. */
type Row=[number,number,number,number]
const valRows:Row[]=[
  [.755,0,0,0],[1.12,0,0,0],[1.126,.788,.788,0],[1.161,.813,.813,0],[1.38,.81,.81,0],
  [1.388,.81,.81,.718],[1.422,.81,.81,.746],[2.894,.773,.773,.715],[2.929,.771,.771,.682],
  [2.936,.771,.771,0],[2.964,.744,.744,0],[2.971,0,0,0]
]
const sillimRows:Row[]=[
  [.755,0,0,0],[1.123,0,0,0],[1.152,.194,0,0],[1.22,.357,.239,0],
  [1.335,.516,.421,0],[1.488,.65,.568,0],[1.681,.751,.675,0],[1.908,.824,.738,0],
  [1.914,.825,.74,.664],[1.945,.831,.748,.704],[2.163,.869,.778,.733],
  [2.371,.877,.789,.741],[2.596,.858,.773,.72],[2.779,.819,.732,.676],
  [2.934,.762,.666,.601],[3.052,.684,.57,.506],[3.122,.609,.498,.416],
  [3.149,.572,.442,0],[3.183,.52,.36,0],[3.215,.44,0,0],[3.249,.321,0,0]
]
const everRows:Row[]=[
  [.755,0,0,0],[1.225,0,0,0],[1.265,.398,0,0],[1.36,.792,0,0],[1.628,.83,0,0],
  [1.694,.848,.492,0],[1.734,.854,.541,0],[1.794,.868,.569,.464],
  [1.844,.88,.577,.507],[2.891,.991,.678,.594],[2.977,.999,.678,.554],
  [3.031,1,.622,.381],[3.066,1,.566,0],[3.113,1,.369,0],[3.175,1,0,0],[3.351,1,0,0]
]

/** A one-car EverLine has two outward-looking ends on the same rigid car.
 * A reversed trailer on either rubber line is rotated by its car parent. */
export function automatedEnd(m:CoachMesh,f:TrainSpec,g:CarSpace,trailing:boolean,mirror=false){
  const val=f.code==='Kj',kn=f.code==='Kn',ever=f.code==='Kk'
  const sign=mirror?-1:1,half=g.half,z=-f.length/2
  const white=f.body,blue=kn?0x407ac0:0x17489f,dark=0x12181e
  const red=0xe53940
  const S=(depth=0):Surface=>(x,y)=>{
    const u=Math.abs(x)/half,rake=val?.237*Math.max(0,y-1.33)/2:.117*(y-1.78)**2
    const curve=val?.105*u**6:.183*u**4+.075*u*u
    return [sign*x,y,sign*(z+.065+curve+rake*(1-.64*u**4)-depth)]
  }
  const edge=S()
  const rows=val?valRows:kn?sillimRows:everRows
  const panel=(a:Row,b:Row,j:1|2|3,c:number,mat:Finish)=>{
    for(const d of sides){
      const width=(row:Row,t:number)=>mix(row[j],j===1?1:row[j-1],t)
      if(width(a,0)===width(a,1)&&width(b,0)===width(b,1))continue
      m.patch(mat,c,(u,v)=>edge(d*half*mix(width(a,u),width(b,u),v),mix(a[0],b[0],v)),6,2)
    }
  }
  for(let k=1;k<rows.length;k++){
    const a=rows[k-1],b=rows[k]
    panel(a,b,1,white,paint)
    panel(a,b,2,blue,paint)
    panel(a,b,3,dark,rubber)
    if(a[3]||b[3]){
      m.patch(pane,0x213645,(u,v)=>edge((2*u-1)*half*mix(a[3],b[3],v),mix(a[0],b[0],v)),16,2)
    }
  }
  const base=f.floor-.225,top=rows.at(-1)!,join=mirror?g.back:g.front
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/half)**2)**.29
  const last=(x:number)=>top[0]+(kn?.033*Math.max(0,1-(x/(half*top[1]))**2):0)
  const across=(lo:(x:number)=>number,hi:(x:number)=>number,c:number,depth=0)=>{
    const face=S(depth)
    m.patch(paint,c,(u,v)=>{
      const x=half*Math.sin(Math.PI*(u-.5))
      return face(x,mix(lo(x),hi(x),v))
    },32,3)
  }
  if(kn)across(()=>top[0],last,blue)
  across(last,cap,ever?blue:white)
  if(val){
    across(()=>2.999,()=>3.219,red,.008)
    across(()=>1.018,()=>1.089,blue,.008)
  }
  for(const d of sides){
    const x=d*half
    const cheek=(lo:number,hi:number,c:number,off=0)=>{
      m.patch(paint,c,(u,v)=>{
        const y=mix(lo,hi,v)
        return [sign*(x+d*off),y,mix(edge(x,y)[2],join,u)]
      },1,12)
    }
    cheek(base,g.eave,white)
    if(val){
      cheek(2.999,3.219,red,.003)
      cheek(1.018,1.089,blue,.003)
      m.patch(paint,0x67b547,(u,v)=>{
        const y=mix(1.456-.246*u,1.855-.594*u,v)
        return [sign*(x+d*.004),y,mix(edge(x,y)[2],join,u)]
      },6,3)
      m.patch(paint,0x67b547,(u,v)=>S(.014)(d*half*mix(.809-.014*v,1,u),mix(1.455,2.123-.268*u,v)),7,3)
    }else if(ever){
      cheek(2.987,g.eave,blue,.003)
      m.patch(paint,blue,(u,v)=>{
        const y=mix(2.936+.183*u,3.24,v)
        return [sign*(x+d*.005),y,mix(edge(x,y)[2],join,u)]
      },4,2)
    }
  }
  for(const roof of [true,false]){
    m.patch(roof?paint:trim,roof?white:dark,(u,v)=>{
      const x=half*Math.sin(Math.PI*(u-.5)),y=roof?cap(x):base
      return [sign*x,y,mix(edge(x,y)[2],join,v)]
    },32,1)
  }
  const sticker=(mat:Finish,id:string,x:number,y:number,w:number,h:number)=>{
    const [u,v,du,dv]=placard[id],label=S(.023)
    for(let k=0;k<12;k++){
      const l=x+w*(.5-k/12),r=l-w/12
      m.card(mat,[u+k*du/12,v,du/12,dv],label(l,y+h/2),label(r,y+h/2),label(r,y-h/2),label(l,y-h/2))
    }
  }
  if(val){
    sticker(ink,'operator',.255,1.246,.443,.147)
    sticker(darkGlyph,trailing?'service':'number',.502,3.098,.388,.146)
  }else if(kn){
    sticker(ink,'operator',0,1.665,.824,.211)
    sticker(ink,'number',0,1.438,.551,.149)
    m.round(trim,0x836030,S(.012),0,.963,.162,.361,.038)
    m.round(trailing?light:paint,trailing?0xd9220d:0xe89517,S(.021),0,.974,.116,.312,.021)
  }else{
    sticker(glyph,'number',0,1.495,.513,.228)
    sticker(darkGlyph,'operator',0,1.011,1.298,.216)
    m.rod(trim,dark,S(.039)(.047,1.714),S(.058)(-.291,2.158),.024,9)
    m.rod(rubber,dark,S(.058)(-.272,2.034),S(.059)(-.529,2.648),.021,7)
  }
  for(const d of sides){
    if(val){
      m.round(trim,0x4c5051,S(.013),d*.652,1.238,.203,.139,.028)
      m.round(trailing?paint:light,trailing?0x49494b:0xfff2d7,S(.022),d*.652,1.238,.144,.091,.017)
    }else{
      if(kn){
        m.fill(trim,0xa1a3a9,S(.033),[[d*.497,.913],[d*.575,1.063],[d*1.047,1.151],[d*1.071,.913]])
        m.fill(paint,white,S(.042),[[d*.538,.931],[d*.596,1.043],[d*1.039,1.126],[d*1.053,.931]])
        m.fill(trailing?light:paint,trailing?0xda2111:0x671b24,S(.052),[[d*.603,.956],[d*.641,1.021],[d*.8,1.06],[d*.798,.956]])
      }
      const bulb=(x:number,y:number,on:boolean,active:number,off:number)=>{
        const l=d*x
        m.rod(trim,dark,S(.007)(l,y),S(.054)(l,y),.113,16)
        m.rod(chrome,0x898c92,S(.054)(l,y),S(.062)(l,y),.084,16)
        m.rod(on?light:paint,on?active:off,S(.062)(l,y),S(.077)(l,y),.064,16)
      }
      bulb(kn?.939:.964,kn?1.018:1.51,!trailing,0xffedcf,0x626263)
      if(ever)bulb(1.193,1.636,trailing,0xef2717,0x992324)
    }
  }
  const P=(x:number,y:number,dz:number):V=>[x,y,sign*(z+dz)]
  m.box(trim,0x252a2c,P(0,.629,.407),[half*1.86,.245,.324])
  m.box(trim,0x35383c,P(0,.525,.267),[1.109,.051,.249])
  m.box(alloy,0x707373,P(0,.418,.088),[.436,.076,.31])
  m.housing(alloy,0x757575,P(0,.569,.047),[.46,.236,.32],.04)
  for(const d of sides){
    m.rod(trim,0x70787a,P(d*.109,.582,-.078),P(d*.109,.582,-.124),.101,12)
    m.rod(rubber,dark,P(d*.109,.582,-.125),P(d*.109,.582,-.136),.069,12)
    if(!m.distant){
      m.rod(trim,0x777b7a,P(d*.348,.603,.284),P(d*.348,.63,.121),.074,10)
      m.box(trim,0x454a4f,P(d*.327,.541,.169),[.135,.206,.136])
      for(let i=0;i<4;i++)m.box(trim,0x797e80,P(d*.337,.482+.039*i,.084),[.115,.019,.065])
      m.tube(rubber,0x272929,[P(d*.164,.419,.051),P(d*.297,.322,.009),P(d*.443,.301,.013),
        P(d*.516,.342,.054),P(d*.561,.541,.257)],.023)
      m.rod(trim,0x8c8483,P(d*.443,.301,.008),P(d*.493,.325,.033),.026,7)
    }
    if(kn||ever){
      const width=kn?.395:.32
      m.housing(paint,kn?white:blue,P(d*(half-width*.78),kn?.481:.642,.36),[width,kn?.56:.24,.603],.068)
      if(kn&&d===1)m.box(paint,white,P(0,.203,.341),[1.923,.062,.415])
    }else{
      m.housing(trim,0x31353b,P(d*.744,.635,.245),[.533,.273,.186],.032)
      m.box(trailing?light:paint,trailing?0xeb2428:0x8a1b1c,P(d*.791,.649,.132),[.247,.092,.04])
    }
  }
  if(!m.distant){
    const limit=half-.23,h=val?1.374:1.816
    m.housing(trim,0x3a434a,P(0,(h+f.floor)/2-.018,.613),[2*limit,h-f.floor,.421],.037)
    m.box(rubber,0x202931,P(0,h-.023,.61),[2*limit,.034,.482])
    m.tube(rail,0xaaaeb2,[P(-limit,h-.053,.795),P(-limit,h+.093,.795),P(-limit+.06,h+.147,.795),
      P(limit-.06,h+.147,.795),P(limit,h+.093,.795),P(limit,h-.053,.795)],.015,10)
  }
}
