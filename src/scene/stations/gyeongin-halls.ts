import type {Course,Platform} from '../../course.ts'
import {dongincheonBridge} from './dongincheon.ts'
import {gapAt} from '../way.ts'
import {osanCentre} from './osan-centre.ts'

// Station halls over the surface tracks of Line 1. The limits are the
// OSM building footprints in seoul-buildings.bin, in metres from the stopping
// centre and from the middle of the tracks to the right, for a train which
// runs from Yeoncheon through Seoul to Incheon or Sinchang. The city layer
// omits the same rows by their centres.
export type Hall={
  from:number;to:number;left:number;right:number;top:number
  wall:number;stripe:number;roof:number;glass:number
  // Tiled columns and any suspended ceiling below the hall.
  post?:'round'|'square'|'plain'|'stone'|'panel';tile:number;belt?:number;ceiling?:number
  vault?:number
  /** Glazed drum over the middle of the roof. */
  drum?:number
  /** Taller front standing before the middle of both street walls. */
  block?:number
  /** Glazed lift tower beside the street stairs. */
  lift?:{glass:number;crown:number;rise:number}
  /** Arched window over the eaves of both street walls. */
  brow?:number
  /** Overhang of the roof and the colour of its edge. */
  eave?:number
  trim?:number
  /** Bowed roof along the front, over a glazed upper wall. */
  bow?:number
  /** Arched centre of both street fronts. */
  arch?:{half:number;spring:number;rise:number;paint:number;roof:number;deep:number;
    /** Foot of the glass and head of the open doorway below it. */
    sill?:number;door?:number;porch?:boolean
    /** Quarter rounds of green glass stepping down beside the arch. */
    steps?:number}
  /** Share of each storey which is glass, .42 without a reading. */
  pane?:number
  /** Round corner drum of the front, up to the roof. */
  corner?:number
  /** Bowed panelled front, on the side of exit 1. */
  bowed?:-1|1
  /** Where the straight walls stop before the curved end of Uijeongbu. */
  curved?:number
  /** Dark roof climbing along the front, on the side of exit 1. Sides are to
   *  the right of the same train. */
  swept?:-1|1
  /** Panels in the window rows, which leave narrow windows between them. */
  bay?:number
  /** Glazed bay standing out over the square; sides as for `bowed`. */
  oriel?:-1|1
  /** Colour of a half-round name sign on the roof. */
  disc?:number
  /** End over the square, to the right of the same train, which the
   *  roof climbs to. */
  head?:{rise:number;kind:'facet'|'frame';panels:readonly number[]}
  /** Half length of a second roof on posts over the middle. */
  float?:number
  /** Hipped roof over the middle. */
  hip?:number
  /** Wide steps straight into the front under a glazed barrel; the ground
   *  floor has no windows. */
  mouth?:number
  /** Glass of the barrel over the street stairs. */
  porch?:number
  /** Porch in front of the street doors. */
  portal?:{paint:number;crown:'arch'|'barrel'|'gable';fill:number}
}
export type Form={
  // Folded sheets with raised eaves and the later curved version stand on two
  // girders. Wings rise from a single girder, straight or on curved ribs.
  // Sheds and vaults cover both tracks, with translucent sheets over them.
  // A lean roof rises from posts beside the outer wall towards the track.
  // A dish is flat between its two rows and rises over the edges.
  roof:'fold'|'arch'|'dish'|'wing'|'gull'|'shed'|'vault'|'lean'
  rows:1|2
  // Translucent sheets between the opaque ones.
  patch?:number
  // Four splayed tubes on a plinth replace each post.
  splay?:boolean
  // Glazed from a low parapet to the eaves.
  wall?:'brick'|'glazed'
  // Steelwork where platform-details.json has no reading.
  beam?:number
  skylight?:number
  /** Round lamps on the beams besides the tubes: Uiwang (#2966, #2917) and
   * Seryu (#799, #3781). */
  globes?:boolean
  hall?:Hall
  // Another building over the tracks, without stairs to the platforms.
  second?:Hall
}
const hall=(limits:[number,number,number,number],top:number,wall:number,stripe:number,roof:number,glass:number,
  tile:number,rest:Partial<Hall>={}):Hall=>
  ({from:limits[0],to:limits[1],left:limits[2],right:limits[3],top,wall,stripe,roof,glass,tile,...rest})

// Photo readings in docs/seoul-line1-surface-stations.md. Colours and heights
// are estimates. The names in lowConcourse
// (openStation.ts) have their halls below the tracks.
export const forms:Record<string,Form>={
  '143':{roof:'fold',rows:2,hall:hall([-19.4,127.7,-25.5,26.6],15.4,0xaeb3aa,0x3b725c,0x9a9d98,0x4d6a74,0xe4dac6,{post:'round',belt:0x9f7770})},
  '144':{roof:'fold',rows:2,hall:hall([-8,50,-14.2,14.2],13.2,0xc08f86,0x9c5f58,0xb9b2a6,0x3f6a64,0xd9d7cf)},
  // One row of posts under a single girder: straight sheets rise from it at
  // Onsu (#26754), Yeokgok (#503), Sosa (#274) and Bugae (#45592), sheets on
  // curved ribs at Baegun (#4324) and Dongam (#4321).
  '145':{roof:'wing',rows:1,hall:hall([-48.8,25.6,-25,28.6],12.6,0xc6aca2,0x8f5e55,0xb0a59c,0x475960,0xcfab9c,{bow:0xc0452f,portal:{paint:0xc9d2d4,crown:'gable',fill:0xc9d2d4}})},
  '146':{roof:'wing',rows:1,hall:hall([.3,72,-24.1,32.8],15.8,0xc4ad95,0x9a7e69,0xa9a59b,0x46565c,0xd3c9b6)},
  '147':{roof:'wing',rows:1},
  '148':{roof:'fold',rows:2,hall:hall([-58.4,53,-32.1,27.6],37,0xd4d1c8,0xa7a49b,0xb0aea6,0x53656d,0xded8cd,{ceiling:0xac9f93})},
  '149':{roof:'fold',rows:2,hall:hall([-14.2,45,-24.2,27],14.2,0xd1beb0,0x479c92,0xa6a49d,0x3f5a5b,0xd8c9b8,{belt:0x9d5a5e,bay:0xd1beb0,portal:{paint:0x74c9bb,crown:'arch',fill:0xdcc9bb}})},
  '150':{roof:'fold',rows:2,hall:hall([-39,22.8,-43.6,32.1],13.4,0xc3c8c9,0x8d979b,0xd9dcdb,0x42565e,0xc79aa0,{belt:0x7a3f4c,vault:3.6})},
  '151':{roof:'wing',rows:1,hall:hall([-30.8,42.6,-24.4,26.1],13.6,0xd2cbbf,0x3b78a8,0xd5d7d6,0x3e6d92,0xe5e4e8,{post:'round',belt:0xb2986b,vault:4.2,portal:{paint:0xa58a78,crown:'barrel',fill:0xe9ebe9}})},
  '152':{roof:'fold',rows:2,skylight:0xbfe6d2,hall:hall([16.8,173.3,-51.1,67.6],31,0xd0bcb1,0xa68f88,0xa7a39c,0x55646b,0xd9d6cc)},
  '153':{roof:'gull',rows:1,hall:hall([-92.3,-38.1,-19.1,29.2],13.8,0xd6d8d8,0x9b7168,0xc9cccc,0x4f9184,0xdcdcd6,{vault:1.7,porch:0x4fa48c,lift:{glass:0x4f9184,crown:0xd6d8d8,rise:.2},mouth:0x4fa48c})},
  '154':{roof:'gull',rows:1},
  '155':{roof:'fold',rows:2,hall:hall([-35.5,37.5,-17.2,20],13,0xa98078,0x9cc3d3,0x9c9a95,0x487069,0xe1ded3,{porch:0xa9c4b8,lift:{glass:0x5c8c80,crown:0xb9b2aa,rise:3.4},brow:0xb5533a})},
  '156':{roof:'arch',rows:2,hall:hall([-141,-58.5,-31.6,41.9],15,0xcdcbc1,0x8f9290,0xbab8b0,0x4b5d64,0xd2cfc5,{porch:0x5f9187,eave:2.1,oriel:-1,disc:0x2b4f9c})},
  // Curved ribs from a single girder: Dohwa (#4315), Jemulpo (#4313), Dowon
  // (#4310), Dongincheon (#277), Suwon (#28003) and Seryu (#799).
  '157':{roof:'gull',rows:1,hall:hall([-.9,52.1,-15.6,18.4],14.2,0xd5dfd9,0x7fa49a,0xc3c9c5,0x4d7f7a,0xd8d9d2,{porch:0xc4cdc6,disc:0x2b4f9c})},
  '158':{roof:'gull',rows:1,hall:hall([17.9,122.2,-23,33.6],15.2,0xe4c6b0,0xe0bfae,0xb0a79d,0x3f7f79,0xe2d4cb,{belt:0xcf7f84,ceiling:0xdcd5c9,drum:0x3f8f82,block:0xdc9182})},
  '159':{roof:'gull',rows:1,hall:hall([-25.7,52.3,-23.5,23.6],12.8,0xdde1e1,0x86a3d4,0xb9bebd,0x4f6f86,0xcfd9e2,{bay:0x86a3d4,corner:0xdde1e1})},
  '160':{roof:'gull',rows:1,patch:0x8fdccb},
  // The footprints of Gunpo and Uiwang stop over the outer platform and are
  // extended across it.
  '101':{roof:'gull',rows:1,hall:hall([-44.6,.1,-57.2,59.1],16.4,0xd9dcdb,0x9fb0b4,0xc9cdcc,0x6f9aa0,0xdcdbd5,{swept:-1})},
  '103':{roof:'vault',rows:1},
  '104':{roof:'vault',rows:1},
  // A barrel between two rows of posts, #30104 and #32201.
  '105':{roof:'arch',rows:2},
  '106':{roof:'vault',rows:1},
  '107':{roof:'vault',rows:1},
  '108':{roof:'vault',rows:1},
  '109':{roof:'shed',rows:1},
  '110':{roof:'wing',rows:1,hall:hall([-135.7,-66.5,-52,51.2],22,0xbfc2c1,0x9aa3a7,0xb9bdbc,0x55707c,0xb9b2a5,{post:'stone',ceiling:0xd6d2c8,curved:-95.6}),
    second:hall([21.9,51.1,-38.9,22.5],52,0xb2b6b8,0xc4c8c9,0xaeb2b3,0x6b7f88,0xb9b2a5,{post:'stone',ceiling:0xd6d2c8})},
  '111':{roof:'gull',rows:1,hall:hall([-107.1,-15.9,-17.4,31.9],14.8,0xcfd4d5,0x8a5a52,0xbfc3c2,0x4f7580,0xd8d7d0)},
  '112':{roof:'shed',rows:1},
  '113':{roof:'gull',rows:1},
  '114':{roof:'shed',rows:1},
  '115':{roof:'shed',rows:1},
  '117':{roof:'gull',rows:1,hall:hall([91,145.1,-11.5,11.5],12.4,0xd5cbb8,0x9c7a62,0x9fae9b,0x4b625f,0xd9d5c8)},
  '118':{roof:'wing',rows:1,hall:hall([91.5,143.2,-17.5,11.5],12.6,0xd3d2ca,0x5f8f7b,0xaab4ae,0x4b636a,0xd9d7cd,{porch:0x5f9f98})},
  '119':{roof:'wing',rows:1},
  '120':{roof:'arch',rows:2},
  '121':{roof:'gull',rows:1,wall:'brick',hall:hall([-144.3,10.1,-11.5,23.7],12.2,0xc9c1b4,0xa04f45,0xa9a69e,0x4a5c62,0xe4e4df,{belt:0x4f86b8,porch:0x6f8f7c,eave:.9,trim:0x9cc7d8,hip:0x5d9484})},
  '122':{roof:'wing',rows:1,hall:hall([97.7,155.4,-21.5,36.2],13,0xd6d2c7,0x5b92c2,0xb1aea6,0x4d6870,0xd8d5cb,{porch:0x45ab94,lift:{glass:0x3c5563,crown:0x45ab94,rise:1.5}})},
  '123':{roof:'arch',rows:2,hall:hall([-122.3,.2,-28.6,21.2],14.6,0xd3d5d1,0xbfc1bc,0xbdc1c0,0x587d88,0xd3d0c6,{pane:.36})},
  '134':{roof:'gull',rows:1},
  // Two sheets rise from one deep girder over the island (#24753, #20101).
  '137':{roof:'wing',rows:1},
  '138':{roof:'fold',rows:2},
  // The hall over the tracks (#25653, #19868, #19647) is shorter than the OSM
  // footprint, which includes the stairs along the road (gasan-hall.ts).
  'P142':{roof:'fold',rows:2,hall:hall([-12,16,-14.6,30],11.6,0xd6cdb6,0xc6c791,0xd9d8cf,0x4f9184,0xe6e3da,{post:'round',belt:0xa5644a,hip:0x3d8ccb,eave:.7,trim:0xd6cdb6,pane:.62,porch:0x4fa48c,lift:{glass:0x4f9184,crown:0x6d9d92,rise:.6}})},
  'P143':{roof:'gull',rows:1,splay:true,hall:hall([-58.2,28.8,-15.4,16.7],12.6,0xcbb692,0xb6a17e,0xa7a49a,0x3f6a6c,0xe2dfd8,{post:'round',belt:0x9c6248,vault:3.4})},
  '100':{roof:'lean',rows:1},
  '100-1':{roof:'lean',rows:1},
  '100-2':{roof:'wing',rows:1,hall:hall([-28,0,-16.2,55.9],13.4,0xe3e1da,0x8b8f90,0xc9ccca,0x5f8493,0xdfe0dc,{head:{rise:3.4,kind:'facet',panels:[0xd3cabb,0xa39b8e]}})},
  '100-3':{roof:'dish',rows:2,skylight:0xe2e6e4,hall:hall([-49,-19,-32.2,61.9],14.6,0x7d8083,0x55595d,0x6e7274,0x51626d,0xe4e4df,{head:{rise:4.2,kind:'frame',panels:[0xb9bcbe,0xd0d2d2,0x3f4245]}})},
  '116':{roof:'wing',rows:1,hall:hall([6,98,-17.8,54.2],42,0xd9d8d3,0x9a9c9b,0xb5b6b3,0x4f6873,0xe4e2dc,{post:'round'})},
  'P144':{roof:'wing',rows:1,hall:hall([-47.7,21.4,-22.5,22.5],12.4,0xc9c7be,0x4c8f7b,0xa4a7a3,0x4a6066,0xd9d6cc)},
  'P145':{roof:'wing',rows:1,hall:hall([102.8,142.1,-28.4,24.9],11.8,0xe2e0d8,0xa77b5d,0xd1d0c9,0x54666d,0xd5d3cb)},
  'P146':{roof:'wing',rows:1,hall:hall([101.8,138.2,-22.9,43.4],11.6,0xd5cdb8,0x5db09f,0x79bba9,0x47595e,0xd5d3cb,{disc:0x8f9c93})},
  'P147':{roof:'gull',rows:1,hall:hall([-50.8,61.6,-33.3,39.3],15.6,0x4f5355,0x8c9698,0xdbe0df,0x5fa398,0xdcdad4,{post:'plain',ceiling:0xb9b6ae,pane:.74})},
  'P148':{roof:'gull',rows:1,hall:hall([-139.3,-77.8,-37.1,23],12,0xcfd2d1,0x7fa6a0,0xc6cac9,0x4d6b74,0xd8d7cf)},
  'P150':{roof:'gull',rows:1,patch:0xdfe9dd,hall:hall([35.8,66.8,-13,16.8],12.2,0xd6cfbf,0x9f978a,0xb2b0a8,0x4d6169,0xd6d3c8)},
  'P151':{roof:'gull',rows:1,hall:hall([-56,32.8,-20.5,30.9],14.6,0x8c8e8d,0x5a5f63,0xc3c6c6,0x5b7a84,0xd9d9d6,{float:15})},
  'P152':{roof:'wing',rows:1,globes:true,hall:hall([-96.5,-61.9,-60.5,24],14.8,0xb9b2a4,0xc65a35,0xaeaca4,0x46575c,0xd6d2c7,{corner:0xc65a35})},
  'P153':{roof:'gull',rows:1,hall:hall([12.2,35.2,-22,21.1],11.4,0xe0d6bb,0xb8ad93,0x3da287,0x4b5a56,0xd9d4c5,{disc:0x2f3f3a,hip:0x3da287})},
  'P154':{roof:'wing',rows:1,wall:'brick',hall:hall([-128.1,-53.4,-21.1,34.9],10.9,0xd9d0ac,0x86c3b0,0x8fb8a4,0x49645f,0xd9d6c8,{disc:0x2f3f3a})},
  'P155':{roof:'gull',rows:1,hall:hall([-161.2,-56.8,-71.4,34.8],21,0xc2bfb6,0x8f9d9b,0xb3b5b1,0x4d848a,0xd4d3cb,{ceiling:0xa9a7a0})},
  'P156':{roof:'gull',rows:1,globes:true},
  'P157':{roof:'gull',rows:1,hall:hall([-2.8,76.4,-43,40.1],15.2,0xe4e3dd,0xd0693c,0xbebdb6,0x4c6e80,0xdedcd4)},
  'P158':{roof:'wing',rows:1},
  'P159':{roof:'wing',rows:1,hall:hall([-13.2,40,-26.1,36],13.4,0xd2d4d2,0x98a09f,0xb9bcba,0x4e7e7d,0xe0dfd9)},
  'P160':{roof:'wing',rows:1,hall:hall([-98.1,-46.2,-46.1,32.7],14.8,0xe0dfd8,0xb7b6ad,0xb4b5b0,0x485963,0xe6dcc8,{post:'panel',belt:0xb46a58})},
  'P161':{roof:'wing',rows:1,hall:hall([-6.8,33.6,-24.2,28.1],14.4,0xcfc5c0,0xb9aaa6,0xbab6b0,0x5b9a92,0xe7dedc,{bowed:-1})},
  'P162':{roof:'gull',rows:1,hall:hall([47.1,101.2,-14,22.3],13.8,0xd8d7d2,0xd5795a,0xc4c5c1,0x5b8f92,0xe0dccf,{post:'plain',vault:3,ceiling:0xa3a6a9})},
  'P163':{roof:'wing',rows:1,hall:hall([-104.8,-26,-47.3,37.3],14.6,0xe0dccd,0xb59a66,0xb8b6ac,0x4b5f63,0xdcd9cd,{arch:{half:5.4,spring:15.6,rise:4.6,paint:0xddd6c6,roof:0xc2985e,deep:1.8}})},
  'P164':{roof:'wing',rows:1,hall:hall([-4.5,43.7,-34.4,84.1],14.2,0xd8dbdb,0xa3acb0,0xc5cac9,0x4f7683,0xd9dad6,{pane:.78})},
  'P165':{roof:'gull',rows:1},
  'P166':{roof:'gull',rows:1,hall:hall([-18.5,59.3,-49.3,45.5],12.8,0xc3c4be,0xd3a59c,0x2f8a63,0x47776b,0xd8d9d3,{vault:3,arch:{half:6.2,spring:10.4,rise:4.6,paint:0xc3c4be,roof:0x2f8a63,deep:3.4,sill:7.6,door:4.7,steps:5}})},
  'P167':{roof:'gull',rows:1,hall:hall([4.5,69.9,-24.5,45.9],15,0xd8d8d2,0xc88f8a,0xb2b4b0,0x3f6d66,0xd8d8d0)},
  'P168':{roof:'gull',rows:1,hall:hall([105,140.3,-24,25],12.6,0xe0b5ab,0xc88f8a,0xcaa59d,0x4f7a78,0xdad5cc,{vault:4.2,arch:{half:12.5,spring:6.6,rise:5.6,paint:0xe0b5ab,roof:0x4d9a80,deep:1.6,porch:true}})},
  'P169':{roof:'wing',rows:1,beam:0x35806b},
  'P170':{roof:'wing',rows:1,hall:hall([.1,47.4,-18.4,27.9],15,0xd6dadb,0x9aa6ab,0xc9cdcd,0x5d8d96,0xdddcd6,{pane:.82})},
  'P171':{roof:'wing',rows:1},
  'P172':{roof:'shed',rows:1,wall:'glazed'},
  'P173':{roof:'lean',rows:1},
  'P174':{roof:'wing',rows:1},
  'P176':{roof:'vault',rows:1,wall:'glazed'},
  'P177':{roof:'wing',rows:1},
  'P157-1':{roof:'wing',rows:1}
}

// Outermost mapped yard rail below each hall (seoul-yards.bin), in the same
// frame as the limits. Walls and columns stay outside it.
const yard:Record<string,[number,number]>={
  '100-2':[-6,27.8],'100-3':[-5.7,41.8],'116':[-25.8,22],'110':[-16.8,37.2],'101':[-29.7,37.7],'111':[0,12.4],'122':[0,6.2],'123':[-23.7,7.4],'148':[-22,0],'152':[-22.6,25.5],
  '156':[-21,26.8],'P144':[-20.9,23.7],'P147':[-24,16.6],'P152':[-40.6,25.7],'P154':[0,20.2],
  'P155':[-36.4,44],'P157':[-22,26.7],'P160':[-36.8,23.5],'P162':[0,17.4],'P163':[-30.1,22.7],
  'P164':[0,76.2],'P166':[-27.7,32.7],'P167':[0,33.4],'P168':[-20.4,20.4]
}
/** Free distance on one side of a hall, seen in the running direction. */
export function besideYard(c:Course,st:Platform,side:number){
  const row=yard[st.stop.code]
  return row?Math.abs(row[side*c.dir<0?0:1])+2.7:0
}

export function gyeonginForm(c:Course,st:Platform):Form|undefined{
  const id=st.stop.code
  if(!c.line.code.startsWith('K1'))return
  // Codes 142-161 keep this model only where four tracks are drawn.
  return st.layout==='twin'||!(+id>=142&&+id<=161)?forms[id]:undefined
}

// The deck of the Oryu-dong park spans the same tracks towards Gaebong.
// Estimated from the 2020 aerial photographs.
export const oryuDeck={from:-182,to:-62,left:-47,right:52,soffit:7.12,top:9.05}

// Common section of the sheds, estimated from Banghak (#26748).
export const shed={eave:4.95,ridge:7.55,soffit:6.86}
export const covers=(form:Form)=>form.roof==='shed'||form.roof==='vault'

const halls=new WeakMap<Course,{a:number;z:number;soffit:number}[]>()
export const slab=6.46
export function hallsOver(c:Course){
  let rows=halls.get(c)
  if(!rows){
    rows=[]
    for(const st of c.line.code.startsWith('K1')?c.stations:[]){
      const add=(from:number,to:number,soffit:number)=>{
        const p=st.d+c.dir*from,q=st.d+c.dir*to
        rows!.push({a:Math.min(p,q),z:Math.max(p,q),soffit})
      }
      const form=gyeonginForm(c,st)
      for(const over of [form?.hall,form?.second])if(over)add(over.from,over.to,slab)
      if(form&&covers(form))add(-st.half,st.half,shed.soffit)
      if(st.stop.code==='P160')add(osanCentre.from,osanCentre.to,osanCentre.soffit)
      if(st.stop.code==='144'&&st.layout==='twin')add(oryuDeck.from,oryuDeck.to,oryuDeck.soffit)
    }
    halls.set(c,rows)
  }
  return rows
}

/** Height of the structure which carries the overhead line, if any. */
export function soffitAt(c:Course,d:number){
  const over=hallsOver(c).find(h=>d>=h.a-.6&&d<=h.z+.6)
  if(over||c.line.code!=='K1')return over?.soffit
  const st=c.nearest(d),u=(d-st.d)*c.dir,{from,to,soffit}=dongincheonBridge
  return st.stop.code==='160'&&u>from-.8&&u<to+.8?soffit:undefined
}
export const middle=(c:Course,d:number)=>gapAt(c,d)/2

// Centres of the matching OSM rows, including the clipped annexes.
const replaced=new Map([
  [7857,46597],  [-10545,7924],[-11796,7951],[-13609,8163],[-14709,8970],[-16123,9238],[-17260,9093],
  [-18920,8798],[-19911,8700],[-20978,8604],[-22500,8480],[-23917,9162],[-25160,11238],
  [-26305,11204],[-27375,11086],[-28388,11005],[-29669,10786],
  [-8437,9375],[-7827,11082],[-7414,12240],[-6677,14617],[-6102,16342],[-4860,18271],
  [-3767,20060],[-2611,23560],[-2624,24701],[-2622,27181],[-599,29491],[986,31209],
  [1914,33167],[4885,39880],[7519,44027],[7848,46660],[7459,50614],[6747,54464],
  [6627,56486],[8147,60733],[13160,72139],[14671,77178],[15117,81354],[13951,84872],[6631,87500],
  [6010,-19161],[6033,-19026],[6787,-40152],[6127,-17587],[6527,-8613],[7148,-7318],[7912,-4038],[7518,-3256],[7081,-2648],[8280,-50897],[8459,-59357],[7353,-42398],[7323,-42400],
  [-30591,10037],[-30511,10085]
])
export const gyeonginHallRow=(x:number,z:number)=>replaced.get(x)===z
