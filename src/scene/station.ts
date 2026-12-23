import {stoneCore,stoneCoreAt} from './stations/stone-core.ts'
import {idleEdge,idleOuter,middlePair} from './stations/idle-edge.ts'
import {loopRail as chainedRail,railedLoop} from './stations/loop-rail.ts'
import {forestBay,platformDetails,type PlatformDetails} from './platform-details.ts'
import {stationSurvey,type Survey} from './station-survey.ts'
import {stairSides} from './stations/stair-sides.ts'
import {fretKey,twinSeats,octagonBench,plasticSeats,ringSeats,slabSeats,wallSeat,spiralKeys,stoneColumn,stoneRadius} from './stations/plastic-seats.ts'
import {stationKey} from './stations/ansan-line.ts'
import {floorPattern,layFloor} from './stations/line-floors.ts'
import {hangingDisplays,wallCabinet,wallChart,wallPhone,wireBasket} from './stations/platform-charts.ts'
import {paintWall,wallPattern} from './stations/wall-patterns.ts'
import {bucketSeats,columnHead,doorwayMarks,guideWay,finishPitch,floorFinish,orangePads,platformFinish,railwayOpen,secondPhase,slabBench,tactileTint,throughRail,steelStools,loopBench,tileShaft,postLight,wallLight,slabRoute,type Finish} from './platform-finish.ts'
import {centreBoards,centreWall,stripeFlank,wallHalf} from './stations/centre-wall.ts'
import {leanDepth,leanWall} from './stations/lean-wall.ts'
import {stairWalls} from './stations/stair-walls.ts'
import {hallAt,hallFloor,wideHall} from './stations/wide-hall.ts'
import {pierRow,transferPiers} from './stations/transfer-piers.ts'
import {pitAt,transferOpening,transferStairs,type Pit} from './stations/transfer-stairs.ts'
import {elevated,finish,lineTwoLook,repeats,stairAxis} from './stations/line2-finish.ts'
import {centreBlock,centreBlocks,footSeat,footSeats,twinBench,twinBenches,wallShops} from './stations/line34-props.ts'
import {platformShop} from './stations/platform-furniture.ts'
import {metroKit,wallKit} from './stations/metro-kit.ts'
import {agedYellow,airOutlet,edgeCeiling,formBetween,formCeiling,formDado,formFloor,formOuter,formPiers,formSpine,escalator,flightSides,formStep,liftWidth,wallBow,bowStep,bentPlate,wallRuns,platformForm,type Form} from './stations/platform-form.ts'
import {daebangAprons} from './daebang-platforms.ts'
import {splitAprons,splitSide} from './split-side.ts'
import {fourAprons} from './wide-yards.ts'
import {loopRail,passingRail} from './stations/gyeongin.ts'
import {passingRails} from './stations/platform-backs.ts'
import {jongnoPosts} from './stations/jongno-posts.ts'
import {uLineHall,uLineMarks,uLineSeats} from './stations/uline.ts'
import {wheelchairMark} from './stations/sinnae.ts'

import {atriumStairs,planAtrium,uiAtrium} from './stations/ui-atrium.ts'
import {uiGates,uiOpening} from './stations/ui-gates.ts'
import {liftShaft,platformLift} from './stations/platform-lift.ts'
import {uiPiers} from './stations/ui-piers.ts'
import {uiBench,uiFascia,uiHydrant,uiLamps,uiMarks,uiStairs} from './stations/ui.ts'
import {nineConcourse,nineFinish,nineStation} from './nine-station.ts'
import {fitHall,fitStation,fitting,type Fit} from './stations/fitout.ts'
import {block} from './stations/incheon1-islands.ts'
import {incheon1Bank,incheon1Interior,incheon1Underground} from './stations/incheon1-underground.ts'
import {shutScreens} from './stations/incheon1-islands.ts'
import {aisle,bankFlight,incheon2Hall,incheon2Interior,incheon2Underground} from './stations/incheon2-underground.ts'
import {barEdge,barFence} from './stations/seohae.ts'
import {seohaeBank,seohaeInterior,seohaeLane,seohaeUnderground} from './stations/seohae-underground.ts'
import {wonjongWell} from './stations/wonjong.ts'
import {gayangStation,gayangAprons,gayangDoors,updateGayang} from './gayang.ts'
import {gimpoTransfer} from './gimpo-transfer.ts'
import {incheonTerminal} from './incheon-terminal.ts'
import * as T from 'three'
import {Batch,HALF,PI,tint,random,wrapAngle,type ProfilePoint} from './geometry.ts'
import {type Course,type Platform} from '../course.ts'
import {sidingAt,gapAt,gateOfTunnel,proportions,rails} from './way.ts'
import {loopPlan,loopRoad,type LoopPlan} from './nine-loop.ts'
import {type Network,clamp} from '../lines.ts'
import type {Surfaces} from './materials.ts'
import {signs} from './signs.ts'
import {fitStopGuide} from './stop-guide.ts'
import {chains,spareCars} from './spare-cars.ts'
import {PlatformBatch,pierce,stairwell} from './platform-access.ts'
import {konkuk,konkukAccess} from './konkuk.ts'
import {singleBoard} from './platform-screens.ts'
import {openStation,stationDoors,stairWells,wellCentre,wellCentres,belowConcourse,noryangjinAprons,type Apron} from './openStation.ts'
import {everlineWell} from './stations/everline.ts'
import {platformAccess,platformEnd} from './turnout.ts'
import {arexSurface} from './stations/arex.ts'
import {maglevFloor,maglevStop} from './stations/maglev.ts'
import {guroAprons} from './guro-station.ts'
import {guroStation} from './guro-yard.ts'
import {geumjeongAprons} from './geumjeong.ts'
import {sangbongAprons,sangbongJungang} from './stations/sangbong.ts'
import {vendors} from './stations/canopies.ts'
import {expressFence,gyeonginAprons,gyeonginBed} from './gyeongin-station.ts'
import {sindorimAprons} from './sindorim.ts'
import {yongsanAprons} from './han.ts'
import {deckDress,hallFooting} from './stations/bridge-hall.ts'
import {mirrorLamps} from './floor-mirror.ts'
import {bareSlab,slabServices} from './stations/line1-services.ts'
import {buildHall,buildShaft,buried,flight,hallCourse,hallHoles,hallRise,keepHall,planHall,stationHall,type Dress,type Hall} from './concourse.ts'

const themes:Record<string,[number,number,number,number]>={
 // tile, trim, lower dado, ceiling
 G:[0xfcefd9,0xffb127,0x5d5954,0xa59f94],M:[0xf3f1ec,0xe32c30,0x7e8285,0xa2aaa9],
 Mb:[0xfff4db,0xce282e,0x8c7e74,0x9e9690],H:[0xe5ebec,0xafbac5,0x61707c,0x738494],
 T:[0xd0e0de,0x1a9dd2,0x486578,0xb8c3c3],C:[0xe7ebd0,0x229d82,0x526b5a,0x99a39d],
 Y:[0xf8efde,0xd9ac60,0x88644c,0xbab5ab],Z:[0xe9e6eb,0x9184cb,0x544967,0x797a8b],
 N:[0xdceae1,0x1aacb5,0x5e7979,0xa8b8b8],F:[0xf4dfc1,0xc88d56,0x775040,0x987e65],
 A:[0xf5e1d5,0xe26560,0x945643,0xa19d95],I:[0xe5eaf0,0x3b77b7,0x364965,0x858d95],
 S:[0xe3eacc,0x96ba48,0x52635c,0x838b88],E:[0xe9ded6,0xb44878,0x574c58,0x777682]
}
const landmarks:Record<string,number[]>={
  E23:[0x474747,0xb64778,0x121319,0x39393e],
  E06:[0xc1cbc5,0x84bd81,0x385950,0x7d9389],
  E28:[0xc9cbca,0x96374c,0x525957,0x565858],
  G19:[0xe2ca99,0x9b251e,0x4a2721,0x634e42],
  G16:[0xdec9b4,0xb75c32,0x504e44,0x817a6a],
  G15:[0xc1ac99,0xd39b32,0x55352b,0x84796b],
  G11:[0xfcecd2,0xb28a54,0x5b3f2d,0x8c7252],
  G10:[0xffe1b9,0xc77f33,0x635445,0xf3dfbf],
  G09:[0x141618,0xf49523,0x11171b,0x242528],
  G02:[0xcba780,0xa08255,0x473628,0x766457],
  M17:[0xf2dccc,0xb1332e,0x743b33,0xb2a192],
  F16:[0xdbd3c9,0x955a34,0x554838,0x948e85],
  T09:[0xcdd7d9,0x1f94c1,0x475667,0x848890],
  A18:[0xe8d6c8,0xa73b36,0x46201b,0x785c51]
}
// Drink machines against the platform wall of the Gyeongui Line below ground.
// The Gajwa pair is a red coffee machine and a yellow one.
const wallMachines:Record<string,number[]>={K311:[0x9da3a7,0x9da3a7],K313:[0xa9adb1,0xa9adb1],K314:[0xe3e4e2,0xe3e4e2],K315:[0xa51f1f,0xd9cf6a]}
// Photos of these side platforms show a single tactile line, by the doors.
// The studs at the doors are ochre like the rest of the row at Daebang (#20101)
// and Geumcheon-gu Office (#279), not red.
const ochreDoors=new Set(['137','P144'])
// Dobongsan (#783, #26750): studs at the doors; the ochre row runs only at the
// ends of the platform, where it turns across it.
const endGuide=new Set(['113'])
const oneGuide=(route:string,id:string)=>route.startsWith('Kj')||/^KcS?$/.test(route)&&(id==='K111'||id==='K113')
export class Station {
  batch:Batch
  slideA:Batch
  slideB:Batch
  steps:Batch
  st:Platform
  labels:ReturnType<typeof signs>
  private readonly side:number
  private readonly t:Course['line']['train']
  private readonly a:number
  private readonly z:number
  private readonly gap:number
  private readonly edge:number
  private readonly floor:number
  private readonly y:number
  private readonly wall:number
  private readonly farWall:number
  private readonly c:Course
  private readonly palette:number[]
  private readonly survey:Survey
  private readonly details:[PlatformDetails,PlatformDetails]
  // Shared masonry and column layout of the Seoul underground platforms.
  private readonly finish?:Finish
  /** Yellow pads at the doors instead of a strip along the whole edge. */
  private readonly doorPads:boolean
  // Room shapes of single stations: ceilings, wall bases and floors.
  private readonly form?:Form
  /** Open platform with studs at the doors only. */
  private readonly padded:boolean
  private readonly platformAxis:number
  /** Tactile paving. Photographs of Lines 5 and 6 show a duller, warmer yellow. */
  private get yellow(){return /^K[56]/.test(this.c.line.code)?agedYellow:this.finish?tactileTint:0xffffff}
  private readonly luxury:boolean
  private readonly historic:boolean
  private readonly shibuya:boolean
  private readonly stacked:boolean
  /** One track and one platform against its own wall, as on the Eungam loop. */
  private readonly single:boolean
  /** A right-hand platform with a second road along its back, as at Gangdong. */
  private readonly isle:boolean
  /** An island opposite a platform which stands against its own wall. */
  private readonly mixed:boolean
  private readonly elevated:boolean
  private readonly outdoor:boolean
  private readonly gangnam:boolean
  private readonly aprons:Apron[]=[]
  private readonly customAprons?:Apron[]
  private readonly gyeongin:boolean
  private readonly gayang:boolean
  private readonly nine:boolean
  private readonly fit?:Fit
  private readonly fitted:boolean
  private readonly loop?:LoopPlan
  private readonly metal:boolean
  private readonly seed:number
  private boards:readonly string[]=[]
  private readonly group:T.Group
  /** Ticket hall over the platform, and the batches that show it or, from
   * the platform, only the lining of its stairs. */
  private hall?:Hall
  private shaft?:Batch
  private upstairs?:Batch
  private last=0
  private jobs:(()=>void)[]=[]
  constructor(c:Course,kit:Surfaces,st:Platform,net:Network,scene:T.Scene,renderer?:T.WebGLRenderer){
    this.st=st;this.c=c;this.t=c.line.train
    this.a=platformEnd(c,st,-1);this.z=platformEnd(c,st,1)
    this.side=st.side
    this.survey=stationSurvey(c.line.code,st.stop.code)
    this.seed=st.i*23+c.line.code.charCodeAt(0)*31
    this.palette=landmarks[st.stop.code]??themes[c.line.code]??[0xe3e6e7,parseInt(c.line.color.slice(1),16),0x506077,0xaab4c0]
    if(c.line.code.startsWith('K')){
      const line=parseInt(c.line.color.slice(1),16)
      const presets:Record<string,number[]>={
        '강남':[0xf3f3ec,line,0x182440,0xcdd0d2],'성수':[0xdddfdc,line,0x326c5b,0x346759],
        '시청':[0xbcc2ca,line,0x434b59,0xdce0e3],'여의도':[0xebe6df,line,0x634677,0xe4ded5],
        '용산':[0x9a9da4,line,0x515967,0x424853],'고속터미널':[0xd4c5ad,line,0x795843,0xdcd2c2],
        '잠실':[0xeae6d8,line,0x6a747d,0xe6e1df],'동작':[0xc7c9cd,line,0x425863,0xb8bdc4]
      }
      this.palette=presets[st.stop.name]??this.palette
    }
    this.stacked=st.layout==='stacked'
    this.single=this.stacked&&c.line.code==='K6'
    this.isle=st.siding==='behind'
    this.mixed=this.isle||st.siding==='beside'
    this.luxury=['銀座','表参道','日本橋','三越前','六本木','日比谷','大手町','新宿三丁目','東京'].includes(st.stop.name)
    this.historic=['浅草','田原町','稲荷町','上野','門前仲町','浅草橋'].includes(st.stop.name)
    this.shibuya=st.stop.code==='G01'
    this.elevated=st.outside||st.stop.code==='P144-1'
    this.outdoor=this.elevated&&c.line.code.startsWith('K')
    this.gangnam=c.line.code==='K2'&&st.stop.code==='222'
    this.metal=['H','M','Z','E','N','I'].includes(c.line.code)
    this.gap=this.single?2*st.edge+st.width!:['outer','middle','beside'].includes(st.siding!)?sidingAt(c,st.d):gapAt(c,st.d)
    this.edge=st.edge
    this.gyeongin=c.line.code==='K1'&&st.layout==='twin'
    this.gayang=c.line.code.startsWith('K9')&&st.stop.code==='907'
    this.nine=c.line.code.startsWith('K9')&&!this.gayang&&!this.stacked&&!this.outdoor
    this.fit=fitting(c,st)
    this.fitted=!!(incheon2Underground(c,st)??incheon1Underground(c,st)??seohaeUnderground(c,st))
    this.finish=platformFinish(c.line.code,st.stop.code,this.isle?1:st.side,c.dir)
    // The columns of a mixed station stand on its island.
    if(this.mixed&&this.finish)this.finish={...this.finish,posts:'all'}
    this.doorPads=this.finish?.doors==='pads'&&(!this.outdoor||c.line.code==='K8')
    this.form=this.outdoor?undefined:platformForm(c.line.code,st.stop.code)
    // At Gyeyang the blocks lie before the doors only (#24777, #29005).
    this.padded=this.finish?.doors==='pads'&&(railwayOpen(c.line.code)||c.line.code.startsWith('Ki'))||c.line.code==='Ka'&&st.stop.code==='I110'
    this.loop=loopPlan(c,st,this.gap)
    if(this.loop)this.customAprons=this.loop.aprons
    if(this.gayang)this.customAprons=gayangAprons(st,gapAt(c,st.d),sidingAt(c,st.d))
    if(this.gyeongin)this.customAprons=gyeonginAprons(st,gapAt(c,st.d),sidingAt(c,st.d))
    const sangbong=sangbongJungang(c.line.code,st.stop.code)
    if(sangbong)this.customAprons=sangbongAprons(c,st,gapAt(c,st.d))
    if(st.stop.name==='금정'&&st.layout==='twin')this.customAprons=geumjeongAprons(c,st,this.gap)
    if(st.stop.name==='노량진'&&c.track.han)this.customAprons=noryangjinAprons(c,st)
    if(st.stop.name==='용산'&&c.track.han&&c.track.han.road!=='main')this.customAprons=yongsanAprons(c,st)
    this.customAprons??=daebangAprons(c,st)??splitAprons(c,st)??fourAprons(c,st)
    if(st.stop.code==='140'&&c.line.code.startsWith('K1')){
      this.a=st.d-105;this.z=st.d+105
      this.customAprons=sindorimAprons(c,st)
    }
    if(st.stop.code==='141'&&c.line.code.startsWith('K1')){
      const centre=guroStation(c)!
      this.a=centre-105;this.z=centre+105
      this.customAprons=guroAprons(c,st)
    }
    // In the local track frame the near platform serves the simulated
    // train. Reversing the course exchanges both the near and far faces.
    // On paired islands the two faces of the first island serve one
    // direction. The Eungam loop runs in the same direction on both trips.
    const four=fourAprons(c,st)
    const split=(!this.customAprons||!!four||!!this.loop||sangbong)&&(!st.siding||st.siding==='through'||this.mixed)&&
      (st.layout==='side'&&st.side<0||st.layout==='island'&&st.side>0)
    const paired=(st.siding==='outer'||st.siding==='middle')&&st.side>0&&(!this.customAprons||this.gyeongin)
    const loop=c.line.code==='K6'&&st.i>0&&st.i<6
    const inner=st.siding==='inner'&&(c.line.code.startsWith('K1')&&!this.gyeongin||/^K[cf]/.test(c.line.code)||['Kd','Kg'].includes(c.line.code)||c.line.code==='Kh'&&st.stop.code==='K418'||middlePair(c.line.code,st))
    // At Yeongdeungpo a direction can use several different platforms.
    // Its dedicated model selects the photographed numbered platform.
    const numbered=c.line.code.startsWith('K1')&&st.stop.code==='139'
    const dir=!numbered&&(split||paired||inner)?c.dir:0
    this.platformAxis=gapAt(c,st.d)/2
    this.details=[platformDetails(c.line.code,st.stop.code,loop?1:dir),platformDetails(c.line.code,st.stop.code,loop?0:-dir)]
    if(this.single)this.details[1]=this.details[0]
    this.floor=this.t.floor-.026
    this.y=proportions(c).roof+(this.luxury?.46:.18)+(this.shibuya?1.25:c.line.code==='Ke'&&st.stop.code==='A10'?1:0)
    const extra=Math.min(0,sidingAt(c,st.d))
    this.wall=extra+(st.side===1||st.siding==='inner'||this.isle?-2.48:-this.edge-(this.form?.width??clamp(st.width||5.3,4.1,7.7)))
    this.farWall=this.stacked?(st.side>0?this.gap-this.edge:2.45):this.mixed?gapAt(c,st.d)+this.edge+5.8:gapAt(c,st.d)-this.wall
    if(four||splitSide(c.line.code,st.stop.code)){
      this.wall=Math.min(-2.48,this.customAprons![0].left)
      this.farWall=Math.max(this.gap+2.48,this.customAprons![1].right)
    }
    if(sangbong){
      this.wall=this.customAprons![0].left;this.farWall=this.customAprons![1].right
    }
    if(c.line.code==='K7'&&st.stop.code==='709'||c.line.code==='KcN'&&st.stop.code==='K336'){
      const edge=st.edge+(st.width||3.2)
      this.wall=st.side>0?-2.48:-edge
      this.farWall=st.side>0?edge:2.48
    }
    if(this.loop){this.wall=this.loop.wall;this.farWall=this.loop.farWall}
    // A pair of like islands shares one hall, with stairs from each. The
    // single platforms of the Eungam loop have one of their own. At Saejeol the
    // second platform is a side one, and the hall belongs to the island.
    const twins=/^K[567ai]$/.test(c.line.code)&&st.side>0&&(st.siding==='outer'||st.siding==='middle')&&st.stop.code!=='616'
    const saejeol=c.line.code==='K6'&&st.stop.code==='616'
    if(this.finish&&!this.outdoor&&(!this.stacked||this.single)&&!this.nine&&!this.gayang&&!this.customAprons&&!this.fit&&!this.loop&&(!this.mixed||saejeol)&&c.line.code!=='Kl'&&
      (!st.siding||st.siding==='through'||twins||saejeol)&&(st.half>28||c.line.code==='Kn'||c.line.code==='Kb'&&this.fitted&&incheon2Hall(st))&&!konkuk(c,st)&&!['709','142','728'].includes(st.stop.code)){
      // The opening takes in the escalators beside the stairs.
      const {floor,y,wall,farWall,stairWell:[low,width]}=this
      if(this.fitted){
        // The hall takes the bank of stairs which climbs along the track.
        const bank=st.d+(c.line.code==='Ka'?incheon1Bank:c.line.code==='Ki'?seohaeBank:0),mid=(wall+farWall)/2
        const lane=c.line.code==='Ki'?seohaeLane(st.stop.code):aisle
        const near=(wall-st.edge-lane)/2,paired=c.line.code==='Ki'&&twins,wide=paired?wonjongWell:st.side>0?block:-st.edge-lane-wall
        const isle=this.gap/2
        const stairs=(paired?[isle+.05,wall+farWall-isle+.05]:twins?[isle,wall+farWall-isle]:st.side>0?[mid]:[near,wall+farWall-near]).map(x=>bankFlight(bank,x,wide))
        this.hall=planHall(st,floor,y,wall,farWall,stairs.map(s=>s.flight),stairs[0])
      }else this.hall=planHall(st,floor,y,wall,farWall,(st.side>0&&!twins||this.single?[low]:[low,wall+farWall-low]).map(x=>flight(st.d-9.5,x,width,y-floor)))
      this.hall.tall=hallRise(c.line.code,st.stop.code)
    }
    // The other Ui stations with a hall upstairs. At Solbat Park to Hwagye
    // the gates stand on the platform's own level.
    if(this.finish&&c.line.code==='Kl'&&['S110','S120','S121'].includes(st.stop.code)){
      const {floor,y,wall,farWall}=this
      this.hall=planHall(st,floor,y,wall,farWall,[wall+1.06,farWall-1.06].map(x=>flight(st.d-9.5,x,2,y-floor)))
    }
    if(this.finish&&uiAtrium(c,st))this.hall=keepHall(st,planAtrium(st,this.floor,this.y,this.wall,this.farWall))
    const structure=new PlatformBatch(c,kit,'Station / '+st.stop.name)
    this.batch=structure
    this.slideA=new Batch(c,kit,'Screen doors A');this.slideB=new Batch(c,kit,'Screen doors B')
    this.steps=new Batch(c,kit,'Gap fillers')
    // Stations can switch from porcelain to glazed tile. Decode the three
    // PBR channels on separate frames instead of making the first platform
    // draw upload them along with all the new vertex buffers.
    if(renderer&&!this.outdoor){
      const finish=kit.material(this.wallFinish())
      if(finish instanceof T.MeshStandardMaterial){
        for(const source of [finish.map,finish.normalMap,finish.roughnessMap])
          if(source)this.jobs.push(()=>renderer.initTexture(source))
      }
      const decorative=st.stop.code==='G09'?['street-print','jade-post']:st.stop.code==='G10'?['ochre-post']:[]
      for(const key of decorative)this.jobs.push(()=>renderer.initTexture(kit.material(key).map!))
    }
    const sheets:(()=>string)[]=[]
    this.labels=signs(kit,c,st,net,sheets)
    if(this.form?.core!==undefined&&!this.form.coreShape){
      const at=(n:number)=>c.stations[st.index+n]?.stop
      this.boards=centreBoards(kit,st.stop.code,st.stop,at(-1),at(1),sheets)
    }
    this.group=new T.Group()
    this.group.name=st.stop.name
    // Canvas text, texture transfer and modelling run in separate frames,
    // well ahead of the platform. Nothing partial enters the visible scene.
    for(const paint of sheets){
      this.jobs.push(()=>{
        const texture=kit.material(paint()).map!
        if(renderer)renderer.initTexture(texture)
      })
    }
    // Gwangmyeong builds the outer shuttle platforms and the KTX
    // islands together. There is no screen-door line at this station.
    if(this.stacked&&['902','A05'].includes(st.stop.code))this.jobs.push(()=>gimpoTransfer(
      this.batch,st,this.labels,this.floor,[this.slideA,this.slideB],this.steps))
    else if(st.stop.code==='P144-1')this.jobs.push(()=>this.canopy())
    else if(st.stop.code==='161'&&c.line.code==='K1')this.jobs.push(()=>incheonTerminal(
      this.batch,st,this.labels,this.floor,this.gap,[this.slideA,this.slideB],(d,x,s)=>this.bench(d,x,s),this.steps))
    else if(st.stop.code==='139'&&c.line.code.startsWith('K1'))this.jobs.push(()=>this.platformDoors(),()=>this.canopy())
    else this.jobs.push(()=>this.platform(),()=>this.platformDoors(),()=>this.furniture(),
      ()=>this.canopy(),()=>this.ends())
    if(c.line.code.startsWith('K'))this.jobs.push(()=>{
      if(st.siding==='bypass'||this.gyeongin&&st.side<0&&this.aprons[0]?.fence)return
      if(this.customAprons&&c.track.han?.road==='main'||st.stop.code==='142'&&st.side===1)return
      if(st.stop.code==='139'&&st.platform==='8')return
      fitStopGuide(this.batch,st,this.labels.stop,this.labels.indicator)
    })
    // The floor under a ceiling mirrors its lamps, whatever draws them.
    if(!this.outdoor){
      this.batch.lamps=[]
      this.jobs.push(()=>this.mirrorFloor())
    }
    if(st.absent)this.jobs=[]
    this.jobs.push(()=>structure.registerExits(st,this.gap,this.aprons))
    if(this.hall||this.nine||this.fit||this.outdoor)this.jobs.push(()=>{
      // Some modules only lay out their hall together with the platform.
      if(!this.hall)return
      const {wall,ceiling,finish}=this.dress(),shaft=this.shaft=new Batch(hallCourse(c,this.hall),kit,'Stair lining')
      buildShaft(shaft,this.hall,wall,finish,ceiling)
      this.group.add(shaft.finish().group)
    })
    for(const b of [this.batch,this.slideA,this.slideB,this.steps])
      this.jobs.push(()=>this.group.add(b.finish().group))
    this.jobs.push(()=>scene.add(this.group))
    if(!renderer)this.prepare(true)
  }
  get pending(){return this.jobs.length>0}
  get solid(){
    const inner=this.upstairs?.group.visible?this.upstairs:this.shaft
    return [this.batch,this.slideA,this.slideB,this.steps,...inner?[inner]:[]]
  }
  /** Nothing is missing for somebody on foot here. */
  furnished(ground:(x:number,z:number)=>number){
    return !this.pending&&(!this.hall||!!this.upstairs?.group.visible||!buried(this.c,this.hall,ground))
  }
  /** Shows the ticket hall to somebody on foot nearby. True when that
   * changed what there is to stand on. */
  visit(near:boolean,ground:(x:number,z:number)=>number){
    const {hall}=this
    if(!hall||this.pending||near===!!this.upstairs?.group.visible)return false
    if(near&&!buried(this.c,hall,ground))return false
    if(near&&!this.upstairs){
      const b=this.upstairs=new Batch(hallCourse(this.c,hall),this.batch.kit,'Ticket hall')
      b.lamps=[]
      buildHall(b,this.st,hall,this.dress(),this.labels)
      mirrorLamps(b,b.lamps,[hall],hall.y,3,hall.doors?[]:[hall.well,...hall.moving?[hall.moving]:[]].flatMap(([from,to])=>hallHoles(hall).map(([left,right])=>({from,to,left,right}))))
      b.lamps=undefined
      hallFooting(b,this.st,hall,ground)
      const {group}=b.finish()
      // Above the ground the walls and the ceiling keep the sun out.
      if(this.outdoor)group.traverse(o=>{if(o instanceof T.Mesh&&o.receiveShadow&&!(o.material as T.Material).transparent)o.castShadow=true})
      this.group.add(group)
    }
    this.upstairs!.group.visible=near
    if(this.shaft)this.shaft.group.visible=!near
    return true
  }
  private mirrorFloor(){
    const lamps=this.batch.lamps??[],holes=this.pits.map(p=>({from:p.from,to:p.to,left:p.x-p.half,right:p.x+p.half}))
    mirrorLamps(this.batch,lamps,this.aprons,this.floor,this.shine(),holes)
    this.batch.lamps=undefined
  }
  /** How clearly the stone shows the lamps, from the photographs of each line. */
  private shine():1|2|3{
    const code=this.c.line.code,id=this.st.stop.code
    // Line 9 shows crisp lines of light too: photos 233, 28553, 30203 and 23480.
    if(this.nine||floorFinish(code,id,false)==='paving-gloss')return 3
    // Sangok, Seongnam, the Byeollae extension and the halls of Incheon Line 1
    // outside the list there have the stone without the polish.
    if(code==='K7'&&id>='760'||code==='K8'&&Number(id)<810||code==='Ka')return 1
    return this.finish?2:1
  }
  private dress():Dress{
    const {details:[near],survey,palette:[tiles,trim,,ceiling],finish}=this
    if(this.outdoor)return deckDress(this.c.line.code,this.st)
    const common=platformDetails(this.c.line.code,this.st.stop.code,0)
    // Every hall of Line 9 has broad round columns and no coloured stripe: photos
    // 30259, 30205 and 28159, 40988 at Yeouido, 43149, 30189 and 44591 further on.
    if(this.nine)return {finish:nineFinish,wall:0xe6e7e5,line:0xd3d3ce,post:0xe9eae8,floor:0xcfcfca,ceiling:nineFinish.ceiling,round:true}
    // White panels and stout round columns in every hall of the Shinbundang
    // line: photos 41706, 25887, 43757 and 44768.
    if(this.c.line.code==='Kg'&&this.fit)return {finish:nineFinish,wall:0xe9eae9,line:0xd9dad8,post:0xeeefee,floor:0xc6c4be,ceiling:nineFinish.ceiling,round:true}
    // The halls of the Incheon, Seohae and Ui lines stand on stout round columns.
    // So do those of the Gimpo Goldline and the airport railway.
    const own=/^K[em]$/.test(this.c.line.code),stout=own||this.fitted||this.c.line.code==='Kl'
    // Rough stone blocks line the hall of Jeongneung (26650, 40466).
    const blocks=this.c.line.code==='Kl'&&this.st.stop.code==='S119'?{wall:'granite' as const}:{}
    return {finish:stout?{...finish!,radius:own?.72:.6,...blocks}:finish!,wall:near.tile??survey.tile??tiles,line:trim,
      post:near.postColor??survey.postColor??tiles,floor:near.floor??survey.floor??0xffffff,
      ceiling:common.ceiling??survey.ceiling??ceiling,round:stout||(near.round??survey.round??finish!.round??false)}
  }
  prepare(immediate=false){
    do{this.jobs.shift()?.()}while(immediate&&this.jobs.length)
  }
  /** Count texture repeats from the station. Joints laid out from the far
   * end of a long line fray where 32-bit coordinates run out of digits. */
  private origin(pitch:number){return this.finish?Math.round(this.st.d/pitch)*pitch:0}
  private wallFinish(){
    if(this.finish)return `wall-${this.finish.wall}` as const
    return this.luxury?'porcelain':this.historic?'tile':this.metal?'cement':'tile'
  }
  private platform(){
    const {batch:b,a,z,wall,farWall,side,gap,y,floor:f,st,edge:e}=this
    if(st.stop.code==='142'&&this.c.line.code==='K1')return
    if(st.stop.code==='728'&&this.c.line.code==='K7')return
    const [tiles,trim,dark]=this.palette
    // Seoul's blocks are nearer orange than the lemon yellow of Tokyo.
    const tactile=this.yellow
    // The polished, pale stone on this pair of platforms reflects the
    // ceiling lights even in the wall-side aisle behind the columns.
    const polished=this.c.line.code==='Kg'&&['D09','D10'].includes(st.stop.code)
    const luminous=(d:number)=>{
      const pool=Math.cos((d-st.d)*Math.PI/5.8)**2
      const sideLight=.35+.5*pool
      return (.91+sideLight*.39)*(this.finish?1:['G09','G10','E28'].includes(st.stop.code)?1.25:1)
    }
    const arex=arexSurface(this.c,st)
    const maglev=maglevStop(this.c,st)?maglevFloor(st):undefined
    const yard=this.c.line.code==='K9'&&st.stop.code==='901'
    const floorLight=polished?(d:number)=>luminous(d)*1.12:luminous
    // Tactile pads at the doors only, laid by the station's own model.
    const orange=!!this.outdoor&&orangePads(this.c.line.code,st.stop.code)
    const pads=arex||yard||orange||this.c.line.code==='Km'
    const university=konkuk(this.c,st)
    const dangsan=this.c.line.code==='K2'&&st.stop.code==='237'
    const inlay=floorPattern(this.c.line.code,st.stop.code)
    const geumjeong=st.stop.name==='금정'&&st.layout==='twin'
    const shed=elevated(this.c,st),look=lineTwoLook(this.c,st)
    const suspended=university?konkukAccess(st):dangsan?[]:shed?[platformAccess(this.c,st)]:undefined
    const apron=(left:number,right:number,fence=side>0||st.siding==='inner'?0:left===wall?-1:1)=>{
      this.aprons.push({left,right,fence})
      const detail=side>0&&!['outer','middle','beside'].includes(st.siding!)?platformDetails(this.c.line.code,st.stop.code,0):
        this.details[(left+right)/2>this.platformAxis?1:0]
      const base=this.gyeongin?-.59:-.39
      const down=this.pits.find(p=>p.x>left&&p.x<right)
      const wells=this.outdoor?stairWells(this.c,st):this.pitWells
      if(!suspended)pierce(a,z,left,right,wells,[wellCentre(this.c,st,left,right)],(u,v,l,r)=>{
        // The lip of the slab follows the platform edge, not the stair opening.
        // The rear wall of an open platform stands on its outer face.
        const ll=left+(this.outdoor&&fence<0?.03:0),rr=right-(this.outdoor&&fence>0?.03:0)
        const near:ProfilePoint[]=l===left?[[ll,base,.17],[ll,.37,.38],[ll+.135,f-.15,.54]]:[[l,base,.17],[l,f-.15,.54]]
        const far:ProfilePoint[]=r===right?[[rr-.135,f-.15,.54],[rr,.37,.38],[rr,base,.17]]:[[r,f-.15,.54],[r,base,.17]]
        b.sweep('cement',u,v,[...near,...far],0xa4a39d,2)
      })
      const floor=(start:number,end:number,l:number,r:number)=>{
        // Carry the opening through the full depth of the suspended slab.
        if(suspended)b.sweep('cement',start,end,[[l,f-.15],[l,-1.36],[r,-1.36],[r,f-.15],[l,f-.15]],0xa4a39d,2)
        // Narrow strips beside a stair opening must not fold back over
        // their own centreline as the edge highlights reach inwards.
        const scale=Math.min(1,(r-l)/2.2)
        // Keep the same inset tile pitch across the full Dangsan slab.
        const laid=look?.floor??this.finish?.floor
        // The floor of Jangam is one rough pour without joints.
        const poured=this.c.line.code==='K7'&&st.stop.code==='709'
        // The Bucheon and Byeollae extensions are paved with 0.6 m slabs.
        const code=Number(st.stop.code),large=this.c.line.code==='K7'&&code>=751||this.c.line.code==='K8'&&code<810
        const repeat=poured?2:dangsan?((right-left)/2+1.08)*4/13:laid?repeats[laid]:large?2.4:this.finish?finishPitch.paving:2.12
        b.sweep(poured?'cement':dangsan?'dangsan-floor':laid?finish(b.kit,laid):this.finish?floorFinish(this.c.line.code,st.stop.code,!!this.outdoor):'granite',start,end,[[l,f-.16,.55],[l,f],[l+.31*scale,f,.9],[l+1.05*scale,f,1.28],[(l+r)/2,f,1.1],[r-.45*scale,f],[r,f],[r,f-.16,.38]],look?.paving??maglev??this.fit?.floor??detail.floor??this.survey.floor??0xffffff,repeat,1.55,undefined,floorLight,false,undefined,this.origin(repeat))
      }
      if(this.outdoor&&belowConcourse(st)){
        const mid=shed?stairAxis(left,right,fence):wellCentre(this.c,st,left,right)
        const ever=everlineWell(this.c,st,fence||(left<this.platformAxis?-1:1))
        let start=a
        for(const {d,half} of wells.length?wells:(suspended??[platformAccess(this.c,st)]).map(d=>({d,half:1.08}))){
          floor(start,d-7,left,right)
          floor(d-7,d+7,left,mid+(ever?.[0]??-half))
          floor(d-7,d+7,mid+(ever?.[1]??half),right)
          start=d+7
        }
        floor(start,z,left,right)
      }else if(down){
        floor(a,down.from,left,right);floor(down.to,z,left,right)
        floor(down.from,down.to,left,down.x-down.half);floor(down.from,down.to,down.x+down.half,right)
      }else floor(a,z,left,right)
      const hall=left===wall||right===farWall?hallAt(this.form,st.d,left===wall?wall:farWall,left===wall?1:-1,this.c.dir):undefined
      if(hall)hallFloor(hall,floor)
      if(look?.border){
        // Polished granite between the screen doors and the brick paving.
        const x=fence<0?right:left
        b.sweep('granite',a,z,[[x+fence*.05,f+.004],[x+fence*1.5,f+.004]],look.border,1.6,1.55,undefined,floorLight)
      }
      if(this.form)for(const [a1,z1] of down?[[a,down.from],[down.to,z]]:[[a,z]])formFloor(b,this.form,a1,z1,left,right,f,[left===wall?.02:1.02,right===farWall?.02:1.02],[st.d-9.5,this.side<0&&left!==wall?this.gap-this.stairWell[0]:this.stairWell[0],this.stairWell[1]],this.side<0?left===wall?[right-(this.form.row??2.35),-1]:[left+(this.form.row??2.35),1]:undefined,st.d)
      if(this.form&&down)for(const s of [-1,1])formFloor(b,{...this.form,lane:undefined},down.from,down.to,s<0?left:down.x+down.half,s<0?down.x-down.half:right,f,s<0?[1.02,.11]:[.11,1.02],undefined,undefined,st.d)
      if(this.finish?.inlay&&!this.outdoor){
        // Dark granite bands cross the platform at every column.
        const color=parseInt(this.finish.inlay.slice(1),16)
        for(let i=-Math.floor((st.half-3)/6.2);i*6.2<st.half-3;i++)
          b.face('paving',st.d+i*6.2,(left+right)/2,f+.003,right-left-(this.finish.doors==='pads'?.24:1.9),.6,0,color,-HALF)
        if(side>0&&this.finish.clad==='bond'){
          // Another band joins the columns, over a square around each foot.
          const mid=(left+right)/2
          b.sweep('paving',a,z,[[mid-.3,f+.005],[mid+.3,f+.005]],color,1.6)
          for(let i=-Math.floor((st.half-3)/6.2);i*6.2<st.half-3;i++)
            b.face('paving',st.d+i*6.2,mid,f+.007,1.8,1.8,0,color,-HALF)
        }
      }
      if(inlay&&this.finish){
        // Keep the inlay off the stair openings.
        const holes=this.outdoor&&belowConcourse(st)?suspended??[platformAccess(this.c,st)]:[]
        let start=a
        for(const end of [...holes.map(d=>d-7),z]){
          if(end>start)layFloor(b,inlay,start,end,left,right,f,this.origin(finishPitch.paving),floorLight,fence)
          start=end+14
        }
      }
      for(const s of [-1,1]){
        if((geumjeong||detail.forest||look||this.nine||this.fit)&&fence===s)continue
        const x=s<0?left+.3:right-.3
        // The line along the wall breaks off at a hall or an opening.
        const gap=hall&&Math.abs(x-hall.wall)<.4?hall:down&&Math.abs(x-down.x)<down.half?down:undefined
        for(const [a1,z1] of gap?[[a,gap.from],[gap.to,z]]:[[a,z]])b.sweep('paint',a1,z1,[[x-.025,f+.003],[x+.025,f+.003]],0xebe7d6)
      }
      for(const s of [-1,1]){
        if(this.gayang)continue
        const x=s<0?left:right
        if(fence===s){
          if(this.gyeongin)expressFence(b,a,z,x,s,f)
          else if(barEdge(this.c,st))barFence(b,a,z,x,s,f)
          else continue
        }
        if(!this.nine&&!this.fit&&!detail.forest&&!pads&&!this.doorPads&&!this.padded){
          const mark=x-s*.64
          // One row of ochre studs on the Line 1 surface platforms (#20497, #20490, #285).
          if(this.outdoor&&this.c.line.code.startsWith('K1')){
            const runs=endGuide.has(st.stop.code)?[[a,a+7],[z-7,z]]:[[a,z]]
            for(const [p,q] of runs)b.sweep('door-studs',p,q,[[mark-.152,f+.014],[mark+.152,f+.014]],0xdba951,.304,2)
            if(runs.length>1&&s<0)for(const d of [a+2.4,z-2.4])b.sweep('door-studs',d-.152,d+.152,[[left+.8,f+.014],[right-.8,f+.014]],0xdba951,.304,2)
          }
          else{
            b.sweep('bumps',a,z,[[mark-.152,f+.014],[mark+.152,f+.014]],tactile,.304,2)
            // One row of studs on the Gyeongui-Jungang and Gyeongchun lines.
            const x2=mark-s*.23
            if(!/^K[cf]/.test(this.c.line.code))b.sweep('ribs',a,z,[[x2-.068,f+.011],[x2+.068,f+.011]],tactile,.29,2)
          }
        }
        const strip=x-s*.042
        b.sweep('base',a,z,[[strip-.034,f+.005],[strip+.034,f+.005]],0xe3e1d6)
        b.sweep('steel',a,z,[[x+s*.01,.72],[x+s*.01,.77]],0xb3bcc5)
        const shine=university?(right-left)/2-1.08:2.48
        const gleam=(start:number,end:number,reach:number)=>{
          if(this.outdoor&&reach>1.3)b.sweep('reflection',start,end,[[x-s*1.27,f+.022],[x-s*reach,f+.022]],0xe2ebff,1)
        }
        // No sheen in the air over the steps.
        let lit=a
        for(const {d,half} of wells){
          const mid=wellCentre(this.c,st,left,right)
          gleam(lit,d-7,shine);gleam(d-7,d+7,Math.min(shine,Math.abs(x-mid)-half));lit=d+7
        }
        gleam(lit,z,shine)
        const turning=this.fitted&&st.siding==='middle'&&x>e+1&&x<gapAt(this.c,st.d)-e-1
        if(!turning)for(let d=a+.3;d<z-.3;d+=.75){
          b.box('rubber',d,x-s*.13,f+.012,.18,.012,.055,0x292f31)
        }
      }
      if(this.finish?.trail&&!everlineWell(this.c,st,1)&&(left===wall||right===farWall)){
        const x=left===wall?left+.95:right-.95
        b.sweep('ribs',a,z,[[x-.15,f+.009],[x+.15,f+.009]],0xfbd484,.3)
      }
      if(!this.nine&&!this.fit&&!this.gayang&&!dangsan&&!geumjeong&&!detail.forest&&stairwell(this.c,st).outer<1.1&&!oneGuide(this.c.line.code,st.stop.code)&&!look&&!pads&&!(this.outdoor&&this.c.line.code.startsWith('K1'))&&(this.outdoor&&!this.padded&&!this.finish?.lead&&!/^K[34]$/.test(this.c.line.code)&&!(/^K[cf]/.test(this.c.line.code)&&this.finish?.guide===false)||this.finish?.guide!==false)&&(left===wall||right===farWall)){
        const x=left===wall?left+1.45:right-1.45
        // Older stations keep their pale guiding slabs instead of yellow ones.
        if(detail.guide===undefined){
          // At Namwirye the guiding path only serves the middle of the platform.
          const half=this.outdoor&&this.doorPads?40:st.half+100
          b.sweep('ribs',Math.max(a,st.d-half),Math.min(z,st.d+half),[[x-.15,f+.009],[x+.15,f+.009]],/^K[56]/.test(this.c.line.code)?this.yellow:0xfbd484,.3)
        }
        else b.sweep('base',a,z,[[x-.15,f+.009],[x+.15,f+.009]],detail.guide)
      }
    }
    if(this.customAprons){
      for(const p of this.customAprons)apron(p.left,p.right,p.fence)
    }else if(this.isle){
      apron(sidingAt(this.c,st.d)+e,-e,0);apron(gap+e,farWall,1)
    }else if(st.siding==='beside'){
      apron(e,gap-e);apron(gapAt(this.c,st.d)+e,farWall,1)
    }else if(st.siding==='outer'||st.siding==='middle'){
      const right=gapAt(this.c,st.d),bars=barEdge(this.c,st)?1:undefined
      apron(e,gap-e,bars);apron(right-gap+e,right-e,bars&&-1)
    }else if(st.siding==='inner'){
      const extra=sidingAt(this.c,st.d)
      apron(extra+e,-e);apron(gap+e,gap-extra-e)
    }else if(st.siding==='bypass'){
      const extra=sidingAt(this.c,st.d)
      apron(wall,extra-e);apron(gap-extra+e,farWall)
    }else if(this.c.line.code==='K7'&&st.stop.code==='709'||this.c.line.code==='KcN'&&st.stop.code==='K336'){
      if(side>0)apron(e,farWall,1)
      else apron(wall,-e,-1)
    }else if(this.single&&side>0)apron(e,farWall,1)
    else if(side>0)apron(e,gap-e)
    else {apron(wall,-e);if(!this.stacked)apron(gap+e,farWall)}
    if(this.gyeongin){
      // The Oryu-dong freight yard spans the station and already owns
      // the continuous formation under the main lines.
      if(st.stop.code==='144')return
      const left=Math.min(0,sidingAt(this.c,st.d)),right=gapAt(this.c,st.d)-left
      pierce(a,z,left-2.62,right+2.62,stairWells(this.c,st),wellCentres(this.c,st,this.aprons),
        (u,v,l,r)=>gyeonginBed(b,u,v,()=>l+2.62,()=>r-2.62))
    }else if(suspended){
      b.sweep('bed',a,z,[[-e,-.41],[gap+e,-.41]],0x4f4e4c,2.8)
      b.sweep('cement',a,z,[[-e,-1.36],[-e,-.42],[gap+e,-.42],[gap+e,-1.36]],0x767771,2.2)
    }else pierce(a,z,wall,farWall,this.outdoor?stairWells(this.c,st):this.pitWells,wellCentres(this.c,st,this.aprons),
      (u,v,l,r)=>b.sweep('bed',u,v,[[l,-.41],[r,-.41]],0x4f4e4c,2.8))
    if(this.outdoor||this.gayang)return
    if(!this.outdoor)jongnoPosts(b,st,a,z,f,y)
    if(this.loop)loopRoad(b,st,this.loop,a,z,y,rails)
    if(this.nine){
      this.hall=nineConcourse(st,this.aprons,f,y,wall,farWall)
      return nineStation(b,st,this.aprons,this.labels,a,z,f,y,wall,farWall,this.hall)
    }
    if(this.fit){
      const hall=fitHall(this.c,st,this.fit,this.aprons,f,y,wall,farWall)
      if(hall){this.hall=keepHall(st,hall);hall.tall=hallRise(this.c.line.code,st.stop.code)}
      return fitStation(b,st,this.fit,this.aprons,this.labels,a,z,f,y,wall,farWall,hall)
    }
    if(this.fitted)return (this.c.line.code==='Ka'?incheon1Interior:this.c.line.code==='Ki'?seohaeInterior:incheon2Interior)(b,st,this.aprons,this.labels,a,z,f,y)
    const ginza=st.stop.code==='G09',kyobashi=st.stop.code==='G10'
    if(this.form&&(side<0||this.mixed)&&!this.stacked){
      // Piers stand between the two running roads which lie side by side.
      const twice=st.siding==='beside'?gap+gapAt(this.c,st.d):gap
      formPiers(b,this.form,a,z,st.d,twice,y,st.stop);formBetween(b,this.form,a,z,st.d,twice,y)
    }
    const metro=side<0&&!!this.finish&&/^K[1-4l]/.test(this.c.line.code)
    // The wall of a station can step forward past the stairs.
    const second=secondPhase(this.c.line.code,st.stop.code)
    const runs=[...wallRuns(this.form,a,z,st.d,wall,1,this.c.dir),...wallRuns(this.form,a,z,st.d,farWall,-1,this.c.dir)]
    for(const sign of [1,-1]){
      const open=uiOpening(this.c,st,sign)
      if(this.finish)uiPiers(b,st,this.dress(),open?[[open[0]-.2,open[1]+.2]]:sign>0?[[st.d-11.5,st.d-2.9],[st.d+1.4,st.d+2.9]]:[],
        sign>0?wall:farWall,sign,f,y)
      if(!open)continue
      const [x]=runs.splice(sign>0?0:runs.length-1,1)[0]
      runs.push([x,sign,a,open[0]],[x,sign,open[1],z])
      uiGates(b,open,x,sign,f,y,this.dress(),this.labels,st.stop.code==='S111')
    }
    for(const [x,sign,a,z] of runs){
      const {detail,pattern,kind:wallKind}=this.wallLook(sign)
      const wallMat=wallKind?`wall-${wallKind}` as const:this.wallFinish()
      const beside=this.single?sign===-side:this.mixed?sign<0:side<0
      if(beside&&!this.isle&&(this.single||!this.stacked)&&(this.finish||detail.bench!==undefined||detail.benchSeatCount)){
        for(const off of st.half<=20.8?[-14.1,14.1]:[-37.6,-18.8,18.8,37.6]){
          if(Math.abs(off)+2<st.half&&st.d+off>a&&st.d+off<z){
            this.bench(st.d+off,x+sign*.51,-sign)
            // Wall benches of Lines 5 and 6 stand two together.
            if(second&&this.labels.charts&&Math.abs(off)<20&&st.d+off-2.6>a)wireBasket(b,st.d+off-2,x+sign*.42,f)
            if(second&&this.labels.charts&&Math.abs(off+2.4)+2<st.half&&st.d+off+3.4<z)this.bench(st.d+off+2.4,x+sign*.51,-sign)
          }
        }
      }
      const high=this.elevated?(this.shibuya?1.68:f+1.63):y
      const finish=landmarks[st.stop.code]?tiles:this.luxury?0xb8c1ce:tiles
      const panels=this.labels.plaque?.panels,leaning=!!this.form?.tilt&&beside
      if(leaning)leanWall(b,{a,z,x,sign,f,ceiling:f+this.form!.height,y:high,key:wallMat,tile:wallKind?finishPitch[`wall-${wallKind}`]:b.kit.tile[wallMat as keyof typeof b.kit.tile],
        color:pattern?.tile??detail.tile??this.survey.tile??finish,dado:this.form!.dado,well:sign>0?[st.d-9.8,st.d-.14]:undefined})
      else if(panels){
        // Large panels behind the name strip. Keep their joints behind the
        // enamel bands and terminate them at the existing 4.7 m bay frames.
        const [pitch,count,shade]=panels,face=x+.008*sign
        b.sweep('paint',a,z,[[x,-.36,.19],[x,.86,.52],[x,1.36,.86],[x,2.7,1.05],[x,high,.71]],detail.tile??this.survey.tile??shade,1.4,1.6,undefined,luminous)
        const stripe=this.labels.plaque!.stripe,first=st.d-2.38-Math.ceil(st.half/4.7)*4.7,wide=4.7/count
        if(stripe!==undefined)for(let i=0,d=first;d<z;d=first+wide*++i)
          if(i%2&&d+wide>a)b.sweep('paint',Math.max(a,d),Math.min(z,d+wide),[[face-.003*sign,-.36,.19],[face-.003*sign,.86,.52],[face-.003*sign,1.36,.86],[face-.003*sign,2.7,1.05],[face-.003*sign,high,.71]],stripe,1.4,1.6,undefined,luminous)
        for(let h=2.49-2.5*pitch;h<high;h+=pitch)
          b.sweep('base',a,z,[[face,h],[face,h+.009]],0x696968)
        for(let d=first;d<z;d+=wide)
          if(d>a)b.sweep('base',d-.004,d+.004,[[face,-.36],[face,high]],0x686866)
      }else{
        const tileSize=wallKind?finishPitch[`wall-${wallKind}`]:b.kit.tile[wallMat as keyof typeof b.kit.tile]
        b.sweep(detail.forest?'base':wallMat,a,z,wallLight(this.c.line.code,high).map(([h,k])=>[x,h,k]),pattern?.tile??detail.tile??this.survey.tile??finish,tileSize,1.6,undefined,luminous,false,undefined,this.origin(tileSize))
        if(this.form?.jut&&(sign>0?a:z)===st.d+sign*this.form.jut[0])formStep(b,this.form,st.d,sign>0?wall:farWall,sign,f,high,wallMat,tileSize,pattern?.tile??detail.tile??this.survey.tile??finish)
        if(pattern&&wallKind)paintWall(b,pattern,{a,z,x,sign,floor:f,top:high,centre:st.d,half:st.half,dir:this.c.dir,wall:wallKind,light:luminous,shade:wallLight(this.c.line.code,high)})
      }
      // In some bored halls the wall leans in from below the name band, and
      // everything on it follows.
      const near=this.aprons.reduce((p,q)=>Math.abs((p.left+p.right)/2-x)<Math.abs((q.left+q.right)/2-x)?p:q)
      const bow=beside&&this.form?wallBow(this.form,near.right-near.left,y-f):undefined
      const bands=this.c.line.code==='Kl'?[[f+.022,.044,0x5c5e61]]:detail.forest?[[f+.054,.108,0x626161]]:this.labels.plaque?[[f+.06,.12,0x2a2829],...(this.labels.plaque.bands??[])]:
        ginza?[[.89,.2,dark],[3.91,.255,trim],[3.73,.052,0x908a7c]]:
        kyobashi?[[f+.11,.22,dark],[3.53,.17,0x795d41],[3.76,.27,0xb6a28a]]:[[f+.11,.22,dark],[f+.48,.056,trim],[3.34,.11,trim],[3.5,.03,dark]]
      if(kyobashi)b.sweep('strip',a,z,[[x+.037*sign,3.35],[x+.037*sign,3.53]],0xffb260)
      for(const [height,size,color] of bands){
        if(height>=high||leaning)continue
        // Match the light level of the printed sign across wall joints.
        const enamel=this.labels.plaque?.enamel&&height>f+.1
        const q=x+.022*sign,light=enamel?.647:1
        const line:ProfilePoint[]=bow?[-.5,-.25,0,.25,.5].map(o=>[q+bow(height+size*o-f)*sign,height+size*o,light]):[[q,height-size/2,light],[q,height+size/2,light]]
        b.sweep(enamel?'strip':'paint',a,z,line,color,1,bow?bowStep:3.2)
      }
      const hall=hallAt(this.form,st.d,sign>0?wall:farWall,sign,this.c.dir)
      if(hall&&x===hall.rear)wideHall(b,hall,{f,y,top:high,wall:wallMat,tile:wallKind?finishPitch[`wall-${wallKind}`]:1,color:pattern?.tile??detail.tile??this.survey.tile??finish,
        bands,postColor:detail.postColor??0xe6e4dc,base:detail.base??0x373433,board:this.labels.transferDown??this.labels.exit})
      if(this.elevated){
        b.sweep('steel',a,z,[[x,high-.03],[x,high+.065]],0x777f86)
        if(this.shibuya)b.sweep('glass',a,z,[[x,high],[x,5.9]],0xabcfe7)
      }
      if(leaning){/* The dado leans with its wall. */}
      else if(this.form&&beside&&!this.isle)formDado(b,this.form,a,z,x,sign,f,pattern?.tile??detail.tile??this.survey.tile??finish,st.d)
      else if(this.form)formOuter(b,this.form,a,z,x,sign,f,y,detail.tile??this.survey.tile??tiles)
      const facing=sign*HALF
      // Count the boards that actually exist. A route map, exit or name
      // sign must not consume an advert slot. Opposite walls start two
      // campaigns apart, so the four faces of each pair show all four prints.
      let campaign=(this.seed+(sign===1?0:2))%4,openBays=0
      const posters=(d:number,h:number,inset:number)=>{
        for(const dz of [-.84,.84]){
          b.box('steel',d+dz,x+inset*sign,h,.105,1.59,1.59,0x565d64)
          b.face(this.labels.ads[campaign]??'ad'+campaign,d+dz,x+(inset+.062)*sign,h,1.47,1.47,facing,tint(0xffffff,.69))
          campaign=(campaign+1)%4
        }
      }
      const bare=/^K(5M?|[678])$/.test(this.c.line.code)&&!detail.forest
      // No posters are seen on the walls of the Byeollae extension.
      // The walls from Gangil to Hanam Geomdansan have no large route maps either.
      const plain=bare&&(this.c.line.code==='K8'&&Number(st.stop.code)<810||this.c.line.code==='K5'&&Number(st.stop.code)>553)
      const kit=beside&&!leaning&&!this.form?.lining&&metroKit(this.c.line,st.stop.code)
      let index=0
      for(let d=st.d-Math.floor((st.half-3)/4.7)*4.7;d<z-2.06;d+=4.7,index++){
        if(d<a)continue
        // The flight and the way out panel take this stretch of the near wall.
        if(this.c.line.code==='Kl'&&(sign>0||this.hall)&&side<0&&d>st.d-13.5&&d<st.d-2)continue
        if(this.hall?.open!==undefined&&d>st.d-22&&d<st.d-2)continue
        const gates=uiOpening(this.c,st,sign)
        if(gates&&d>gates[0]-2.2&&d<gates[1]+2.2)continue
        const slot=Math.round((d-st.d)/4.7)*this.c.dir
        const isLabel=detail.forest?slot%4===0:Math.abs(d-st.d)<1||index%3===1
        if(ginza){
          // A continuous charcoal wall, silver street scenes and discreet
          // joints. Alternating name boards, art and commercial panels.
          const bay=index%6
          if((bay===0||bay===3)&&d+6.74<z){
            b.face('street-print',d+2.35,x+.038*sign,2.26,9.29,2.91,facing)
            b.face('glass',d+2.35,x+.043*sign,2.26,9.29,2.91,facing,0x485667)
          }else if(bay===2||Math.abs(d-st.d)<1||d+2.52>z){
            b.box('steel',d,x+.08*sign,2.48,.127,.846,3.82,0x44494d)
            b.face(this.labels.nameFor(sign<0),d,x+.151*sign,2.48,3.74,.775,facing)
          }else if(bay===5){
            posters(d,2.48,.068)
          }
          for(const dz of [-.026,2.32])b.box('base',d+dz,x+.047*sign,2.23,.016,3.02,.018,0x18191a)
          continue
        }
        if(!this.elevated){
          const h=2.49
          if(isLabel&&this.labels.plaque){
            const {width,height,edge,at:h=2.49}=this.labels.plaque
            if(edge!=null)b.box('steel',d,x+.037*sign,h,.074,height+.054,width+.054,edge)
            // Allow for the chord of the board against a curved wall.
            // At Yeonsinnae the arrow otherwise sinks into the colour band.
            if(bow)b.place(bentPlate(bow,h-f,height),this.labels.nameFor(sign<0),d,x+.078*sign,h,width,height,1,undefined,facing)
            else b.face(this.labels.nameFor(sign<0),d,x+.078*sign,h,width,height,facing)
          }else if(isLabel){
            b.box('steel',d,x+.073*sign,h,.126,.861,3.96,0x333c44)
            b.face(this.labels.nameFor(sign<0),d,x+.145*sign,h,3.83,.8,facing)
          }else if(detail.forest&&Math.abs(slot)!==10){
            forestBay(b,d,x,sign,f,(slot%2===0?1:-1)*this.c.dir)
          }else if(plain||bare&&(index%5===2?index%10!==2:index%6!==0)){
            // Framed charts and emergency phones hang in some of the open bays,
            // clear of the stairs.
            const {charts}=this.labels
            if(beside&&second&&charts&&(d<st.d-14||d>st.d+3)){
              if(index%6===5)wallChart(b,charts,d,x,sign,f,this.c.line.code==='K6',bow)
              else if(index%12===9)wallPhone(b,charts,d,x,sign,f,bow)
              else if(index%12===3)wallCabinet(b,d,x,sign,f,bow)
            }
          }else if(!detail.forest&&index%5===2&&(beside&&second||metro&&index%10!==2)){
            // Metro walls stay bare between a few framed charts. Lines 5 to 8
            // carry the band, benches and few posters instead.
          }else if(index%5===2&&beside||detail.forest){
            // Framed charts on Lines 7 and 8 are not wider than a pair of posters.
            const w=/^K[78]$/.test(this.c.line.code)?2.9:4.53
            if(this.finish?.doors==='studs')b.box('steel',d,x+.113*sign,h,.2,w/4+.06,w+.05,0xb4b8ba)
            else b.box('paint',d,x+.113*sign,h,.2,w/4+.12,w+.11,0x32353d)
            b.face(this.labels.map,d,x+.227*sign,h,w,w/4,facing)
          }else if(this.c.line.code!=='Kl'){
            // The Ui-Sinseol Line sells no advertising space on its platforms.
            posters(d,h,.061)
          }
          if(kit&&d>a+3&&d<z-3)wallKit(b,slot,d,x,sign,f,isLabel&&!this.form?.dado?(this.labels.plaque?.at??2.49)-(this.labels.plaque?.height??.8)/2-.05:undefined,this.c.dir)
          if(!this.finish)b.box('base',d+2.32,x+.023*sign,high/2,.048,high,.029,0x62676b)
          if(this.luxury)b.box('steel',d+2.22,x+.068*sign,high/2,.074,high,.1,0x8a8172)
        }else{
          b.box('steel',d,x+sign*.15,high/2+.66,.17,high+1.4,.14,0x788282)
          if(isLabel){
            b.box('paint',d,x+.21*sign,2.7,.11,.81,3.64,0x1a2025)
            b.face(this.labels.nameFor(sign<0),d,x+.28*sign,2.7,3.53,.735,facing)
          }else if(openBays++%3===0){
            // Paired clip frames on the column, keeping views between bays.
            for(const dy of [-.5,.5])b.box('steel',d,x+.231*sign,2.58+dy,.062,.069,3.22,0x73797a)
            posters(d,2.58,.317)
          }
        }
      }
    }
  }
  private platformDoors(){
    const {t,st,gap,edge,side,batch:b,floor:f}=this
    const korea=this.c.line.code.startsWith('K')
    const full=korea||this.c.line.code==='N'&&st.i!==0
    const width=Math.max(1.96,t.doorWidth+.44)
    const top=f+(full?2.57:1.32)
    const trainHalf=this.c.halfTrain
    let start=this.a,end=this.z
    const extensions:{a:number;z:number;doors:number[]}[]=[]
    // The four-car Gwangmyeong shuttle stops in the middle of platforms for
    // ten cars, and towards one end at Guro. Leave all six unused bays closed.
    if(this.c.line.code==='K1G'&&(st.platformLength||st.stop.code==='141')){
      for(const dir of [-1,1]){
        const count=st.stop.code!=='141'?3:dir===this.c.dir?0:6
        if(!count)continue
        const split=st.d+dir*trainHalf,doors:number[]=[]
        for(let i=0;i<count;i++)for(const dz of t.doors)
          doors.push(split+dir*(i+.5)*t.length-dz)
        doors.sort((a,b)=>a-b)
        extensions.push({a:dir<0?this.a:split,z:dir<0?split:this.z,doors})
        if(dir<0)start=split
        else end=split
      }
    }
    // The gates of Line 9 were installed for eight cars.
    const spare=spareCars(this.c,st)
    for(const dir of [-1,1]){
      const cars=spare.filter(d=>(d-st.d)*dir>0)
      if(!cars.length)continue
      const split=st.d+dir*trainHalf
      const doors=cars.flatMap(d=>t.doors.map(dz=>d-dz)).sort((a,b)=>a-b)
      extensions.push({a:dir<0?this.a:split,z:dir<0?split:this.z,doors})
      if(dir<0)start=split
      else end=split
    }
    const positions:number[]=[]
    for(let i=0;i<t.count;i++){
      const centre=st.d+trainHalf-(i+.5)*t.length
      for(const dz of t.doors){
        const d=centre-dz
        positions.push(d)
        const sill=this.c.bodyEdge(centre,dz,side as 1|-1)
        if(edge-sill>.112){
          const pos=side*(sill+.745)
          this.steps.box('steel',d,pos,f-.014,t.doorWidth+.14,.035,.46,0xb7b6af,side*HALF)
          this.steps.box('paint',d,pos-side*.204,f+.007,t.doorWidth+.136,.012,.044,0xf8bb43,side*HALF)
        }
      }
    }
    positions.sort((a,b)=>a-b)
    const strip=this.palette[1]
    const pattern=(edgeX:number,s:number,animated:boolean)=>{
      // Trains turn back from one edge at Jipyeong. The other has a railing.
      if(!animated&&this.c.line.code==='Kc'&&st.stop.code==='K138')return
      if(this.gayang){
        for(const {a,z,doors} of extensions)gayangDoors(b,this.labels,doors,edgeX,s,f,width,a,z,undefined,true)
        return gayangDoors(b,this.labels,positions,edgeX,s,f,width,start,end,animated?[this.slideA,this.slideB]:undefined)
      }
      const x=edgeX+s*.17
      const turning=this.fitted&&st.siding==='middle'&&(edgeX>edge+1&&edgeX<gapAt(this.c,st.d)-edge-1)
      if(turning){
        shutScreens(b,this.a,this.z,positions,edgeX,s,f,width)
        return doorwayMarks(b,positions,edgeX,s,f,width,this.y,false)
      }
      if(korea){
        for(const {a,z,doors} of extensions)stationDoors(b,this.labels,doors,edgeX,s,f,width,strip,a,z)
        stationDoors(b,this.labels,positions,edgeX,s,f,width,strip,start,end,animated?[this.slideA,this.slideB]:undefined)
        const orange=!!this.outdoor&&orangePads(this.c.line.code,st.stop.code)
        const open=this.outdoor&&(this.padded||railwayOpen(this.c.line.code)||this.c.line.code.startsWith('K1'))
        const own=this.c.line.code==='K9'&&st.stop.code==='901'||this.c.line.code==='Kh'&&this.outdoor
        if(this.c.line.code==='K9'&&st.stop.code==='901')doorwayMarks(b,[...extensions.flatMap(e=>e.doors),...positions].sort((a,b)=>a-b),edgeX,s,f,width,this.y,true)
        else if(orange)doorwayMarks(b,[...extensions.flatMap(e=>e.doors),...positions].sort((a,b)=>a-b),edgeX,s,f,width,this.y,true,true,0xe0c4e6)
        else if(open)doorwayMarks(b,[...extensions.flatMap(e=>e.doors),...positions].sort((a,b)=>a-b),edgeX,s,f,width,this.y,this.padded?'single':this.finish?.doors==='line'&&'line',false,tactileTint,this.finish?.patch,ochreDoors.has(st.stop.code)?0xdba951:undefined)
        if(this.c.line.code.startsWith('Kf')&&st.stop.code==='P122')wheelchairMark(b,positions[3],edgeX,s,f)
        if(open&&this.finish?.lead){
          const p=this.aprons.find(p=>edgeX+s>p.left&&edgeX+s<p.right),well=stairWells(this.c,st)[0]
          const from=edgeX+s*((this.padded?.754:.792)+(this.finish.patch?.304:0))
          if(p)guideWay(b,positions,from,wellCentre(this.c,st,p.left,p.right),well?well.d-7.52:st.d-9.07,f)
        }
        if(!own&&!open&&this.finish?.doors&&!this.fit&&(!this.outdoor||this.doorPads)&&!this.details[edgeX>gap/2?1:0].forest){
          doorwayMarks(b,[...extensions.flatMap(e=>e.doors),...positions].sort((a,b)=>a-b),edgeX,s,f,width,edgeCeiling(this.form,this.mixed?edgeX<gapAt(this.c,st.d):side>0&&!this.single,f,this.y),/^K[cl]$/.test(this.c.line.code)?'single':this.doorPads,true,this.yellow)
          if(this.labels.charts&&secondPhase(this.c.line.code,st.stop.code))
            hangingDisplays(b,this.labels.charts,positions,edgeX,s,f,edgeCeiling(this.form,this.mixed?edgeX<gapAt(this.c,st.d):side>0&&!this.single,f,this.y),st.d+1.97)
        }
        else if(!own&&!orange&&!open&&this.fitted&&/^K[ab]$/.test(this.c.line.code))doorwayMarks(b,[...extensions.flatMap(e=>e.doors),...positions],edgeX,s,f,width,this.y,'arrows',false)
        if(uLineHall(this.c.line.code,st.stop.code)){
          const outer=Math.max(...this.aprons.map(p=>s>0?p.right-edgeX:edgeX-p.left))
          uLineMarks(b,positions,edgeX,s,f,outer,belowConcourse(st)?{d:platformAccess(this.c,st)}:undefined)
        }
        if(!this.fit&&this.details[edgeX>gap/2?1:0].forest){
          for(const d of positions){
            b.sweep('bumps',d-width/2,d+width/2,[[edgeX+s*.46,f+.014],[edgeX+s*.764,f+.014]],this.yellow,.304,2)
            for(const u of [d-width*.38,d+width*.38]){
              const p=(v:number,w:number)=>b.coord(u+v,edgeX+s*w,f+.017)
              b.quad('base',p(-.113,.758),p(-.008,.581),p(.008,.581),p(.113,.758),0x292827)
            }
          }
        }
        if(this.c.line.code==='Kl')uiMarks(b,positions,edgeX,s,f,width)
        if(this.c.line.code==='Kl')uiFascia(b,this.a,this.z,x,s,top+.65,this.y)
        if(this.gangnam){
          // White metal lining closes the gap above the doors at Gangnam.
          const base=f+2.92,q=x-s*.115
          b.sweep('base',this.a,this.z,[[q,base],[q,this.y],[x+s*.12,this.y],[x+s*.12,base]],0xd9dad3)
          for(const v of [q-s*.008,x+s*.128])for(let y=base+.12;y<this.y;y+=.334)
            b.sweep('base',this.a,this.z,[[v,y],[v,y+.012]],0x80827f)
          for(let t=this.a;t<this.z;t+=2.4)b.box('steel',t,x,(this.y+base)/2,.259,this.y-base,.019,0x858681)
        }
        return
      }
      let cursor=this.a+.32
      const panel=(first:number,last:number)=>{
        const d=(first+last)/2,l=last-first-.04
        if(l<=0)return
        const wide=Math.max(.1,l-.057)
        b.box('paint',d,x,f+.47,.168,.94,wide,0xe2e4e1)
        b.box('rubber',d,x-s*.072,f+.09,.067,.18,wide,0x41454b)
        b.box('paint',d,x,f+.65,.188,.13,wide,strip)
        b.box('glass',d,x,(top+f+.94)/2,.066,top-f-.95,wide,0x8e9aa3)
        b.box('steel',d,x,top,.179,.086,wide+.05,0x9ea9b1)
        for(const o of [-1,1]){
          b.box('paint',d+o*wide*.485,x,(top+f)/2,.2,top-f,.093,0xc9cdcc)
          b.box('rubber',d+o*wide*.45,x-s*.098,f+.42,.011,.52,.02,0x576168)
          b.box('light',d+o*wide*.475,x-s*.017,top+.052,.12,.028,.095,0xe7a943)
        }
        b.box('steel',d,x-s*.107,f+.32,.027,.048,.26,0x727d82)
        if(l>2.3){
          b.box('base',d,x,f+.47,.192,.94,.033,0x767c82)
          b.box('steel',d,x,(top+f+.96)*.5,.091,top-f-.89,.034,0x828b99)
        }
      }
      for(let i=0;i<positions.length;i++){
        const d=positions[i]
        panel(cursor,d-width*.5)
        cursor=d+width*.5
        for(const o of [-1,1]){
          const leaf=animated?(o<0?this.slideA:this.slideB):b
          const center=d+o*width*.25
          const xx=x+s*.086
          const span=width*.5-.017
          leaf.box('glass',center,xx,f+(top-f)*.57,.033,(top-f)*.78,span,0x8ebed6)
          leaf.box('paint',center,xx,f+.16,.055,.31,span,0x9ba3ab)
          leaf.box('paint',center,xx,f+.72,.055,.06,span,strip)
          leaf.box('steel',center,xx,top-.074,.067,.069,span,0x9da5a9)
          leaf.box('rubber',d+o*.015,xx,f+(top-f)*.49,.045,top-f-.06,.026,0x34383a)
          leaf.box('steel',d+o*(width*.5-.026),xx,f+(top-f)*.49,.057,top-f-.07,.058,0x798393)
          leaf.box('light',center,xx,f+.92,.04,.043,.122,0xd9ddcf)
          b.box('paint',d+o*(width*.5+.19),edgeX+s*1.28,f+.015,.61,.01,.066,strip)
        }
        if(i===positions.length-1&&animated)b.face(this.labels.car,d-width*.5-.62,x-s*.103,f+.71,.86,.267,-s*HALF)
      }
      panel(cursor,this.z-.36)
    }
    if(st.stop.code==='139'&&this.c.line.code.startsWith('K1')){
      if(st.platform!=='8')pattern(edge*side,side,true)
      return
    }
    if(st.stop.code==='142'&&this.c.line.code==='K1'){
      if(side===-1)pattern(edge*side,side,true)
      return
    }
    if(this.customAprons){
      for(const {left,right,fence} of this.aprons){
        if(fence!==-1)pattern(left,1,Math.abs(left-edge)<.01)
        if(fence!==1)pattern(right,-1,Math.abs(right+edge)<.01)
      }
      return
    }
    if(st.siding==='bypass'){
      const extra=sidingAt(this.c,st.d)
      pattern(extra-edge,-1,false);pattern(gap-extra+edge,1,false)
      return
    }
    // Trains stop at one face of each island. The edge of the loop or the
    // through track behind it keeps a plain railing.
    const rail=this.outdoor?this.finish?.through:undefined
    const idle=(x:number,s:number,kind:NonNullable<typeof rail>)=>{
      const q=x+s*.62
      if(this.finish?.trail)b.sweep('ribs',this.a,this.z,[[q-.15,f+.009],[q+.15,f+.009]],0xfbd484,.3)
      throughRail(b,[...extensions.flatMap(e=>e.doors),...positions],this.a,this.z,x,s,f,width,kind)
    }
    if(this.isle)pattern(sidingAt(this.c,st.d)+edge,1,false)
    else if(st.siding==='beside')pattern(gapAt(this.c,st.d)+edge,1,false)
    if(st.siding==='outer'||st.siding==='middle'){
      const right=gapAt(this.c,st.d)
      if(passingRail(this.c.line.code,st.stop.code)){
        // Nothing stops at the inner faces, which only have hand rails.
        passingRails(b,right-gap+edge,1,this.a,this.z,f);passingRails(b,gap-edge*side,-side,this.a,this.z,f)
        pattern(right-edge,-1,false);pattern(edge*side,side,true)
        return
      }
      if(loopRail(this.c.line.code,st.stop.code,this.c.dir)[1])passingRails(b,right-edge,-1,this.a,this.z,f)
      else pattern(right-edge,-1,false)
      if(rail){
        idle(right-gap+edge,1,rail);idle(gap-edge*side,-side,rail)
        return pattern(edge*side,side,true)
      }
      if(barEdge(this.c,st))return pattern(edge*side,side,true)
      pattern(right-gap+edge,1,false)
    }else if(st.siding==='inner'){
      const extra=sidingAt(this.c,st.d),plain=loopRail(this.c.line.code,st.stop.code,this.c.dir)
      // The loops at Songdo have a plain railing, see suin.ts.
      if(this.c.line.code!=='Kd'||st.stop.code!=='K267'){
        if(idleOuter(this.c.line.code,st))for(const [x,s] of [[extra+edge,1],[gap-extra-edge,-1]])idleEdge(b,positions,x,s,f,width,this.a,this.z)
        else if(rail){
          idle(extra+edge,1,rail);idle(gap-extra-edge,-1,rail)
          // Seobinggo keeps its red studs along the refuge tracks (24572),
          // Mangu, Guksu and Neunggok the yellow ones (26728, 37965, 41488).
          if(['K112','K121','K132','K321'].includes(st.stop.code))for(const [x,s] of [[extra+edge,1],[gap-extra-edge,-1]])
            doorwayMarks(b,[...extensions.flatMap(e=>e.doors),...positions].sort((a,b)=>a-b),x,s,f,width,this.y,this.padded?'single':false,false,tactileTint,this.finish?.patch)
        }
        else if(railedLoop(this.c.line.code,st,this.c.dir,true)||railedLoop(this.c.line.code,st,this.c.dir,false)){
          for(const [x,s,near] of [[extra+edge,1,true],[gap-extra-edge,-1,false]] as const)
            if(railedLoop(this.c.line.code,st,this.c.dir,near))chainedRail(b,this.a,this.z,x,s,f)
            else pattern(x,s,false)
        }else{
          if(plain[0])passingRails(b,extra+edge,1,this.a,this.z,f);else pattern(extra+edge,1,false)
          if(plain[1])passingRails(b,gap-extra-edge,-1,this.a,this.z,f);else pattern(gap-extra-edge,-1,false)
        }
      }
    }
    pattern(edge*side,side,true)
    if(!this.stacked)pattern(gap-edge*side,-side,false)
  }
  private furniture(){
    if(this.nine||this.fit||this.fitted)return
    if(this.gayang)return gayangStation(this.batch,this.st,this.aprons,this.labels,this.a,this.z,
      this.floor,this.y,this.wall,this.farWall)
    const {side:s,batch:b,st,floor:f,y,edge:e,gap}=this
    if(this.outdoor||st.siding==='bypass')return
    if(stoneCoreAt(this.c.line.code,st.stop.code)){
      const stairs=st.d-9.5
      stoneCore(b,{a:this.a,z:this.z,d:st.d,f,y,edge:e,gap,stairs,labels:this.labels,
        ceiling:this.survey.ceiling??0xcccac7})
      return this.stairs(stairs,gap/2)
    }
    const [tiles,trim,dark]=this.palette
    const count=Math.floor((st.half-3)/6.2)
    // Both long edges of an island are open, also where it lies on the right.
    const isle=s>0||this.isle,behind=this.isle?sidingAt(this.c,st.d):0
    const center=s>0?gap/2:this.isle?behind/2:(this.wall-e)/2
    const row=isle&&this.finish?.row!==undefined,middle=row&&(this.finish?.row==='centre'||this.c.line.code.startsWith('K2'))
    // Broad drums at Gongdeok stand well back from the doors (558, 3031).
    const drums=this.c.line.code==='Kc'&&st.stop.code==='K312'
    const column=row?center:s>0?e+2.5:-(e+(drums?3.45:this.isle?2.5:this.form?.row??2.35))
    const paired=(st.siding==='outer'||st.siding==='middle')&&s>0
    const plastic=this.finish?plasticSeats(this.c.line.code,st.stop.code):undefined
    const islandSeats=s>0&&!this.single&&!plastic?.ring&&plastic?.twin===undefined&&this.details.some(p=>p.bench!==undefined||p.benchSeatCount)
    if(s>0&&plastic?.twin!==undefined)for(const off of [-46.5,-27.9,21.7,40.3]){
      if(Math.abs(off)+3<st.half)twinSeats(b,st.d+off,center,f,plastic.twin)
    }
    if(islandSeats)for(const i of [0,1]){
      const detail=this.details[i]
      if(detail.bench===undefined&&!detail.benchSeatCount)continue
      const x=i===0?column+.22:2*this.platformAxis-column-.22
      for(const off of [-34.1,-15.5,15.5,34.1]){
        if(Math.abs(off)+2<st.half)this.bench(st.d+off,x,i===0?1:-1)
      }
    }
    const theme=(this.seed%5+5)%5
    const {finish}=this
    const down=this.downStairs
    const ginza=st.stop.code==='G09',kyobashi=st.stop.code==='G10',tochomae=st.stop.code==='E28'
    const defaultRound=finish?.clad==='stone'||finish?.posts==='foot'?false:this.survey.round??finish?.round??(['여의도','강남','동작','성수'].includes(st.stop.name)||!ginza&&!kyobashi&&(this.luxury||this.c.line.code==='E'||theme===1))
    const height=y-f,divider=s>0?this.form?.divider:undefined
    const start=st.d-count*6.2
    const stairs=st.d-9.5
    if(s>0&&this.form?.core!==undefined){
      centreWall(b,this.form,{a:this.a,z:this.z,d:st.d,x:center,f,stairs},this.labels.map,this.form.coreShape&&this.labels.plaque?
        {keys:[this.labels.nameFor(true),this.labels.nameFor(true)],width:this.labels.plaque.width,height:this.labels.plaque.height,y:this.labels.plaque.at??2.49,bands:this.labels.plaque.bands}:
        {keys:this.boards,width:1.4,height:.79,y:f+2.12,frame:0xc9c9c6})
      for(const key of this.boards)b.ownSign(key)
      for(const q of [-1,1]){
        const face=center+q*wallHalf
        for(const off of [-38.5,-24.3,13.6,33.8])if(Math.abs(off)+2<st.half)this.bench(st.d+off,face+q*.34,-q)
        this.vending(st.d-45.5,face+q*.42,-q)
        if(finish?.cabinet)this.cabinet(st.d+30.6,face+q*.27,q)
      }
      return this.stairs(stairs,center)
    }
    // Two banks of eight four-sided screens are set back from the edge
    // along the Shinbundang transfer at the Yeoksam end of Gangnam.
    const ad=this.labels.towerAd
    const pillarX=(x:number)=>x+(x===column?-1:1)*.54
    if(ad)for(const x of [column,gap-column]){
      const q=pillarX(x),d=st.d-this.c.dir*7.5*6.2
      b.box('rubber',d,q,f+2.98,1.65,.42,44.9,0x12181e)
      b.box('base',d,q,f+3.22,1.71,.08,44.97,0x373a3b)
      for(const k of [-1,1])b.box('lamp',d,q+k*.812,f+3.11,.047,.105,44.9,0x96cee7)
    }
    // A single pier stands at the open corner of the stairs, not on the grid.
    const corner=finish?.posts==='foot'&&!isle
    const line=corner?this.stairAxis+this.stairWidth/2+finish.radius*.8+.05:column
    // Round columns go on in the same row past the stairs.
    const beyond=corner?this.form?.after??0:0,drum=corner?this.form?.drum??0:0,after=(i:number)=>i>=count&&i<count+beyond
    const halls=[hallAt(this.form,st.d,this.wall,1,this.c.dir),hallAt(this.form,st.d,this.farWall,-1,this.c.dir)]
    // Nothing else stands in the middle where a block fills the island.
    const filled=centreBlocks[stationKey(this.c.line.code,st.stop.code)],block=filled&&s>0?
      [filled.from,filled.to].map(o=>st.d+o*this.c.dir).sort((p,q)=>p-q):undefined
    if(block)centreBlock(b,block[0],block[1],center,filled.half,f,Math.min(y,f+(this.form?.height??3.3)+.03))
    for(let i=0;i<count*2+1;i++){
      const grid=start+i*6.2
      if(block&&grid>block[0]-1&&grid<block[1]+1)continue
      const single=corner&&grid>stairs-5.6&&grid<=stairs+.6
      // Square posts take the place of the last column before a broad flight.
      const gate=row&&!!(this.form?.flight||this.form?.mouth)&&grid>stairs-5.6&&grid<=stairs+.6
      const mouth=gate?this.form.mouth:undefined,ahead=gate?mouth?.[1]??this.form.flight?.[1]:undefined
      const d=single?stairs+.1-drum:ahead!==undefined?stairs-ahead:grid
      const nearStair=d>stairs-1.5&&d<stairs+10.4
      const far=row?column:this.isle?behind+e+2.5:s<0?gap-line:gap-e-2.5
      const towardYeoksam=(count-i)*this.c.dir
      // The passage behind the doors stays open where no stairs land.
      const beside=d>stairs-11&&d<stairs+(this.form?.stepPost?25:20)
      const posts=!finish||finish.posts==='all'||finish.posts==='stairs'&&beside||
        finish.posts==='foot'&&(single||after(i))
      if(ad&&towardYeoksam>=4&&towardYeoksam<=11){
        for(const x of [column,far]){
          const q=pillarX(x)
          b.box('base',d,q,(y+f)/2,1.21,height,1.21,0xa0a5a6)
          b.box('rubber',d,q,f+1.42,1.41,2.84,1.41,0x13171d)
          b.box('steel',d,q,f+.08,1.42,.16,1.42,0x565e62)
          for(const k of [-1,1]){
            b.face(ad,d,q+k*.709,f+1.35,1.28,2.08,k*HALF)
            b.face(ad,d+k*.709,q,f+1.35,1.28,2.08,k===1?PI:0)
            b.box('lamp',d,q+k*.708,f+2.58,.016,.17,1.28,0xa4d6fc)
            b.box('lamp',d+k*.708,q,f+2.58,1.28,.17,.016,0xa4d6fc)
          }
          b.face('shadow',d,q,f+.024,2.8,2.8,0,0xffffff,-HALF)
        }
        continue
      }
      const [well,span]=this.stairWell,wing=span/2+(this.form?.mouth?.[2]?finish!.radius+.05:.4)
      // A single row parts on both sides of the stairs to the other line.
      const pit=row&&down&&d>down.from-1&&d<down.to+1?down:undefined
      const xs=!posts||drums&&beside||gate&&ahead===undefined?[]:gate?[well-wing,well+wing]:pit?[center-pit.half-.65,center+pit.half+.65]:this.stacked||row?[line]:[line,far]
      if(posts&&paired&&(st.siding==='middle'||this.details.some(p=>p.baseHeight||p.postColor)))xs.push(...xs.map(x=>2*this.platformAxis-x))
      for(const x of xs){
        if(isle&&Math.abs(x-column)<1&&x!==column)continue
        // Columns past the step stand inside the wall.
        if(this.form?.jut&&(d-st.d)*(x===line?1:-1)>this.form.jut[0]-.5)continue
        if(isle&&nearStair&&Math.abs(x-center)<1.25)continue
        if(paired&&this.hall&&nearStair&&Math.abs(x-2*this.platformAxis+center)<1.25)continue
        // Heavy square posts take over where the platform opens into a hall.
        const hall=isle?undefined:x===line?halls[0]:halls[1]
        if(hall&&d>hall.from-.6&&d<hall.to+.6)continue
        const detail=this.details[x>this.platformAxis?1:0]
        // Square white posts stand around the stairs to the other line.
        const byDown=!!down&&d>down.from-1&&d<down.to+1
        // Square piers, often in another colour, carry the edge of the stairs.
        const pier=!isle&&d>stairs-1&&d<stairs+10?this.form?.beside:undefined
        // The last column stands square in front of the step of the wall.
        const last=!isle&&!!this.form?.stepPost&&(d-st.d)*(x===line?1:-1)>this.form.jut![0]-6.7
        const square=byDown||last||gate&&mouth?.[2]!=='round'||pier!==undefined
        const round=beyond>0&&after(i)&&!this.form?.afterSquare||drum>0||!square&&(detail.round??defaultRound)
        const radius=plastic?.octagon?stoneRadius:detail.forest?.432:tochomae?.39:mouth&&square?.34:finish?finish.radius*(round?1:gate?.55:.8):.274+(theme===3?.07:0)
        const paint=st.stop.code==='E23'?0x2c2b30:this.luxury?0xc1bab1:this.historic?0x963d2b:tiles
        const delta=x===line?-s:s
        const pole=(h:number,thick:number,extra:number,mat:string,color:number)=>{
          if(round)thick<=.2&&extra<.007?b.hoop(mat,d,x,h,radius+extra,thick,color):b.pole(mat,d,x,h,radius+extra,thick,color)
          else if(finish?.clad==='stone'||finish?.clad==='marble'&&finish.posts==='all')b.octagon(mat,d,x,h,radius+extra,thick,color)
          else b.box(mat,d,x,h,(radius+extra)*2,thick,((mouth&&square?.6:radius)+extra)*2,color)
        }
        if(this.form?.collar!==undefined){
          // A dark square recess rings the column where it meets the panels.
          const top=f+this.form.height
          b.box('base',d,x,top-.012,2.1,.02,2.1,this.form.collar)
          for(const o of [-1,1]){
            b.box('steel',d,x+o*1.05,top-.02,.05,.045,2.15,0xb9b9b5);b.box('steel',d+o*1.05,x,top-.02,2.15,.045,.05,0xb9b9b5)
          }
        }
        if(drums){
          // Each drum flares into a square recess lit from its rim.
          b.box('lamp',d,x,y-.05,2.3,.02,2.3,0xffefcf)
          for(const o of [-1,1]){
            b.box('base',d,x+o*1.2,y-.09,.12,.14,2.52,0xc9c8c4);b.box('base',d+o*1.2,x,y-.09,2.52,.14,.12,0xc9c8c4)
          }
          for(let k=0;k<4;k++)b.pole('base',d,x,y-.52+.13*k,radius+.02+.012*(k+1)**2,.13,0xa9a7a3)
        }
        // On Lines 2, 3 and 4 the post ends at the low ceiling.
        const shaft=this.form?.ceiling==='flat'&&/^K(2[DS]?|[34])$/.test(this.c.line.code)?Math.min(height,this.form.height+.06):height
        const byExit=Math.abs(d-st.d)<.01?detail.exitPostColor:undefined
        const clad=finish&&!detail.forest?finish.clad:undefined
        const swap=detail.tiled!==undefined&&d>stairs-4&&d<stairs+7
        const stripes=finish?.stripes,coat=stripes&&i%3===1?parseInt(stripes[0].slice(1),16):undefined
        const skin=coat??(byDown?0xe9e7e1:mouth?.[0]??pier??byExit??(beyond>0&&after(i)?this.form?.afterColor:undefined)??(swap?detail.tiled:undefined)??detail.postColor??this.survey.postColor??paint)
        const stone=!byDown&&plastic?.octagon
        if(detail.tiled!==undefined){
          b.place(tileShaft(radius,shaft,true),'post-tile',d,x,f+shaft/2,radius*2,shaft,radius*2,skin)
          for(const h of [.42,2.2])b.place(tileShaft(radius,.3,true),'post-tile',d,x,f+h,radius*2+.012,.3,radius*2+.012,swap?detail.postColor??paint:detail.tiled)
        }else if(stone)stoneColumn(b,d,x,f,f+(this.form?.height??3.3),detail.postColor??this.survey.postColor??paint)
        else if(!(plastic?.spiral&&round)&&(clad==='tile'||clad==='small'&&!round))b.place(tileShaft(radius,shaft,round,finish?.narrow?.07:.1),round?'post-tile':'post-tile-flat',d,x,f+shaft/2,radius*2,shaft,radius*2,/^K[56]/.test(this.c.line.code)?new T.Color(skin).multiplyScalar(postLight):skin)
        else if(st.stop.code==='124'&&this.c.line.code.startsWith('K1'))
          // Speckled stone at Cheongnyangni (#20100, #2461), in four courses.
          for(let j=0;j<4;j++)pole(f+shaft*(j+.5)/4,shaft/4,0,'post-stone',skin)
        else pole(f+shaft/2,shaft,0,plastic?.spiral&&round?spiralKeys[plastic.spiral]:clad==='small'?'post-small':clad==='brick'?round?'post-brick':'post-brick-flat':clad==='marble'?'post-marble':clad==='stone'?'post-stone':clad==='reed'?'post-reed':clad==='bond'?'post-bond':clad==='steel'||this.luxury?'steel':clad&&finish?.seams?'paint':'base',skin)
        if(coat!==undefined)for(const k of [0,PI])
          b.wrap('base',d,x,f+shaft/2,radius+.002,shaft,k,stripes![1+(i-1)/3%(stripes!.length-1)])
        if(stone){
          // The stone already carries its joints, plinth and head.
        }else if(ginza||kyobashi){
          // Layer an anodised reveal, a graded translucent inset and a thin
          // glossy cover. The glass catches the actual station reflections.
          const t=ginza?0xc4e37c:0xffcb79
          pole(f+.12,.24,.014,'steel',0x7d8080)
          pole(y-.11,.22,.012,'steel',0x595551)
          for(const side of [-1,1]){
            for(const off of [-1,1])b.box('steel',d+off*(radius-.025),x+side*radius,f+height*.5,.027,height-.19,.049,0x646360)
            const fx=x+side*(radius+.008)
            const amplitude=ginza?.21:.46
            b.sweep('light',d-radius+.042,d+radius-.042,[[fx,f+.234,1.37],[fx,f+.6,.52],[fx,f+height*.52,amplitude],[fx,y-.63,.45],[fx,y-.218,1.64]],t)
            b.box('glass',d,x+side*(radius+.012),f+height*.5,.006,height-.44,radius*2-.065,0x8e9878)
            b.box('steel',d+side*(radius+.019),x,f+height*.5,radius*2-.03,height-.22,.038,ginza?0x364141:0xbfa47e)
            const front=d+side*(radius+.041)
            b.face(ginza?'jade-post':'ochre-post',front,x,(y+f)*.5,radius*2-.084,height-.49,side>0?PI:0)
            b.face('glass',front+side*.005,x,(y+f)*.5,radius*2-.084,height-.49,side>0?PI:0,0x8c8880)
            for(const h of [f+.24,y-.22])b.box('lamp',d+side*(radius+.04),x,h,radius*2-.048,.035,.012,t)
          }
        }else if(tochomae){
          pole(f+.09,.18,.008,'steel',0x717473)
          for(let dy=1.02;dy<height-.12;dy+=1.04)pole(f+dy,.014,.004,'paint',0x545a5d)
          pole(y-.19,.38,.041,'steel',0x525656)
        }else{
          const h=detail.baseHeight??finish?.plinth??(finish&&/^K[56]/.test(this.c.line.code)?.12:.34)
          // The tall foot at Dongdaemun History & Culture Park is a white panel.
          pole(f+h/2,h,.023,st.stop.code==='536'?'base':'steel',detail.base??this.survey.base??0x505962)
          if(clad){
            if(this.form?.sleeve&&!round&&!byDown){
              const low=this.form.dadoHeight-h
              pole(f+h+low/2,low,.006,'post-marble',this.form.dado??skin)
              for(const u of [-1,1])for(const v of [-1,1])b.box('steel',d+u*radius,x+v*radius,f+shaft/2,.09,shaft,.09,0xb4b6b7)
            }
            // Enamelled panels meet at open joints. Tiles run to the ceiling.
            if(clad!=='tile'&&clad!=='small'&&clad!=='brick'&&clad!=='marble')for(let j=1,n=finish?.seams?3:4;j<n;j++)pole(f+shaft*j/n,.012,.003,'steel',0x77767a)
            // Two thin blades through the shaft leave four upright joints.
            if(finish?.seams&&round)for(const [w,l] of [[(radius+.003)*2,.01],[.01,(radius+.003)*2]] as const)b.box('steel',d,x,f+shaft/2,w,shaft,l,0x77767a)
            if(!byDown&&(detail.band??this.survey.band)&&Math.abs(d-st.d)>(this.form?.bandFrom??0))pole(f+(finish?.bandHeight??2.36),.2,.006,'paint',(detail.band??this.survey.band)!)
            if(this.form?.band&&!byDown)pole(f+2.56,.2,.006,'paint',this.form.band)
            if(finish?.hoops)for(const h of [1.35,2.35])pole(f+h,.12,.004,'steel',0xb4b7b8)
            if(finish?.collar)for(let j=0;j<4;j++)pole(y-.2-j*.12,.07,.006,'steel',0xb9babb)
            if(finish?.capital)columnHead(b,d,x,y,radius,detail.postColor??this.survey.postColor??paint)
            // A low ceiling hides the collar.
            else if(!this.form?.ceiling||f+this.form.height>y-.2)pole(y-.05,.1,.02,'steel',0x9a9c9d)
          }else if(detail.forest){
            for(let j=1;j<=4;j++)pole(f+height*j/5,.011,.004,'steel',0x83857e)
          }else{
            pole(y-.22,.44,.045,'paint',dark)
            pole(y-.5,.096,.012,'paint',detail.band??this.survey.band??trim)
            pole(y-.6,.043,.012,'steel',0xbcc2c5)
            if(theme===0||this.luxury){
              pole(f+.76,.026,.01,'paint',detail.band??this.survey.band??trim)
              pole(f+.82,.016,.01,'paint',dark)
            }
          }
        }
        if(plastic){
          for(const [h,thick,color] of plastic.bands){
            if(plastic.bandTile&&round)b.place(tileShaft(radius,thick,true,finish?.narrow?.07:.1),'post-tile',d,x,f+h,radius*2+.012,thick,radius*2+.012,color)
            else if(round)b.hoop('paint',d,x,f+h,radius+.004,thick,color)
            else pole(f+h,thick,.004,'paint',color)
          }
          for(const [h,thick,color] of plastic.fret)pole(f+h,thick,.0065,fretKey,color)
          for(const [h,thick,extra] of plastic.steel)if(f+h<y)pole(f+h,thick,extra,'steel',0xa9adae)
          if(plastic.fan&&this.form?.ceiling)b.face('slat-fan',d,x,f+this.form.height-.012,plastic.fan,plastic.fan,0,0xffffff,HALF)
          plastic.stripe.forEach(([w,color,mat],n)=>{
            const base=f+.15,top=Math.min(y,f+(this.form?.height??3.3)),r=radius-.022+n*.003
            for(const q of [-1,1]){
              b.box(mat,d+q*r,x,(base+top)/2,w,top-base,.05,color)
              b.box(mat,d,x+q*r,(base+top)/2,.05,top-base,w,color)
            }
          })
          if(plastic.octagon&&x===column&&i%4===1&&(d<stairs-4||d>stairs+13))octagonBench(b,d+3.1,center,f)
          // Leave the way to the stairs free on both sides.
          if(plastic.ring&&i%4===(x===line?1:3)&&(d<stairs-3||d>stairs+12))ringSeats(b,plastic,plastic.ring,d,x,f,radius)
        }
        if(footSeats.has(stationKey(this.c.line.code,this.st.stop.code))&&i%4===(x===line?1:3)&&(d<stairs-3||d>stairs+12))footSeat(b,d,x,f)
        const twin=twinBenches[stationKey(this.c.line.code,this.st.stop.code)]
        if(twin!==undefined&&i%3===1)twinBench(b,d+3.1,x,f,twin)
        if(this.form?.pad)b.sweep('paving',d-1,d+1,[[x-1,f+.012],[x+1,f+.012]],this.form.pad,finishPitch.paving,1.55)
        b.face('shadow',d,x,f+.026,2,1.7,0,0xffffff,-HALF)
        const signX=x+delta*(radius+.025)
        const sheet=this.labels.column
        if(round&&finish&&radius>.4&&this.labels.header&&(!sheet||sheet.bend)){
          // Large sheets follow the curve of the wide Seoul columns, in
          // front of the corners of a flat strip up the shaft.
          const clear=(plastic?.stripe??[]).map(([w],n)=>Math.hypot(radius+.003+n*.003,w/2)+.006)
          const r=Math.max(radius+.008,...clear),height=r*wrapAngle*(sheet?sheet.py/sheet.px:4/3)
          b.wrap('steel',d,x,f+1.62,r-.003,height+.03,delta*HALF,0x8d979b)
          b.wrap(x===line?this.labels.pole:this.labels.farPole,d,x,f+1.62,r,height,delta*HALF)
          if(middle){
            b.wrap('steel',d,x,f+1.62,r-.003,height+.03,-delta*HALF,0x8d979b)
            b.wrap(this.labels.farPole,d,x,f+1.62,r,height,-delta*HALF)
          }
        }else if(this.labels.header){
          const {width,height}=this.labels.column??{width:.5,height:.667}
          b.box('steel',d,signX,f+1.6,.042,height+.037,width+.036,0x8d979b)
          b.face(x===line?this.labels.pole:this.labels.farPole,d,signX+delta*.024,f+1.6,width,height,delta*HALF)
        }else{
          b.box('steel',d,signX,f+1.6,.042,1.52,.408,0x8d979b)
          b.face(this.labels.pole,d,signX+delta*.024,f+1.6,.372,1.485,delta*HALF)
          b.box('steel',d,signX,f+.712,.039,.118,.404,0x84898c)
          b.face(this.labels.operator,d,signX+delta*.021,f+.712,.382,.104,delta*HALF)
        }
        if(i%4===3){
          b.box('red',d,x-delta*(radius+.04),f+1.14,.12,.48,.23,tint(0x881816,.4))
        }
      }
      if(nearStair||block&&d>block[0]-5.8&&d<block[1])continue
      const near=this.details[0]
      const wallBench=(this.single||!isle&&!this.stacked)&&(finish||near.bench!==undefined||near.benchSeatCount||near.forest)
      if(isle&&divider===undefined&&i%5===2&&this.labels.charts&&/^K[56]/.test(this.c.line.code)&&![4,5].includes(Math.round(Math.abs(d-st.d)/6.2)))wireBasket(b,d+1.25,column,f)
      if(!wallBench&&!islandSeats&&!plastic?.ring&&plastic?.twin===undefined&&i%3===1&&i<count*2-1)this.bench(d+3.1,column+s*.22,s)
      if(!wallBench&&divider===undefined&&i%5===0&&!(plastic?.octagon&&i%4===1)&&i<count*2-1)this.vending(d+2.06,isle?center+.07:this.wall+.44,s,isle&&finish?.vending?new T.Color(finish.vending).getHex():undefined)
      if(!near.forest&&!islandSeats&&plastic?.twin===undefined&&i%4===2&&i<count*2-1&&!(finish&&(!isle||this.single))){
        const x=column+s*.24
        b.box('paint',d+3.1,x,f+1.49,.132,1.12,4.15,0x3b4248)
        b.face(this.labels.map,d+3.1,x-s*.075,f+1.49,4,1,-s*HALF)
        for(const o of [-1,1])b.box('steel',d+3.1+o*1.7,x,f+.52,.085,1.04,.085,0x636a70)
      }
    }
    if(this.c.line.code==='Kl'&&s<0){
      if(this.hall?.open)atriumStairs(b,st,this.hall,this.floor,this.y)
      else if(!uiOpening(this.c,st,1)){
        uiStairs(b,stairs,this.wall,this.floor,this.y,1,this.hall?3:0)
        if(this.hall)uiStairs(b,stairs,this.farWall,this.floor,this.y,-1,3)
      }
      uiHydrant(b,st.d+2.15,this.wall,this.floor)
    }
    else{
      const top=this.form?.ceiling?Math.min(y,f+this.form.height+.03):y
      const near=this.stairAxis
      for(const [i,x] of (this.hall?.flights.length===2?[near,this.wall+this.farWall-near]:[near]).entries()){
        this.stairs(stairs,x,i?-1:1)
        if(!this.form?.flightKind)stairSides(b,this.c.line.code,st.stop.code,stairs,x,f,y,top,this.stairWidth)
      }
    }
    if(down)transferStairs(b,down,center,f,y,this.labels.transferDown??this.labels.exit)
    else for(const p of this.pits){
      const {detail,pattern,kind}=this.wallLook(p.x<this.platformAxis?1:-1),wall=kind?`wall-${kind}` as const:this.wallFinish()
      transferStairs(b,p,p.x,f,y,undefined,{wall,tile:kind?finishPitch[`wall-${kind}`]:1,color:pattern?.tile??detail.tile??this.survey.tile??tiles,glass:0x8fb0a8,bare:p.x<this.platformAxis?-1:1})
    }
    this.machines()
    const glazed=!isle&&!this.stacked?platformLift(this.c.line.code,st.stop.code):undefined
    if(glazed)for(const [w,q] of [[this.wall,1],[this.farWall,-1]] as const){
      // Outside the narrow part on either platform.
      liftShaft(b,glazed,st.d+glazed.at,w,q,f,this.form?.ceiling==='flat'?this.form.height:y-f)
    }
    const piers=pierRow(stationKey(this.c.line.code,st.stop.code))
    if(piers){
      const sense=piers.toward*this.c.dir,top=this.form?.ceiling?Math.min(y,f+this.form.height+.03):y
      for(const [x,s] of [[this.wall,1],[this.farWall,-1]])transferPiers(b,piers,sense>0?this.z:this.a,sense,x,s,f,top)
    }
    if(divider!==undefined){
      const p=this.labels.plaque
      formSpine(b,divider,{a:this.a,z:this.z,d:st.d,f,y:this.form?.ceiling==='flat'?f+this.form.height:y,near:column+.5,far:gap-column-.5,
        open:[[stairs-3.4,stairs+12.6],[st.d-49,st.d-43.6],[st.d+43.6,st.d+49]],bands:p?.bands??[],
        board:p&&{at:p.at??2.49,width:p.width,height:p.height,name:back=>this.labels.nameFor(back)}})
    }
    if(finish?.cabinet&&divider===undefined)for(const near of [-25.85,30.55]){
      const o=isle&&!this.single?near:this.lockerBay(near)
      if(Math.abs(o)+2>=st.half)continue
      if(this.single)this.cabinet(st.d+o,s>0?this.farWall-.27:this.wall+.27,-s)
      // Island lockers on lines 5 and 6 stand against a column.
      else if(isle&&/^K[56]/.test(this.c.line.code))this.cabinet(st.d+Math.round(o/6.2)*6.2+1.05,column,0)
      // On line 7 the case and its end panel follow the column.
      else if(isle&&this.c.line.code==='K7'&&finish.posts==='all'&&!row)this.cabinet(st.d+Math.round(o/6.2)*6.2+1.6,column,0)
      // A single row of columns stands on the same line.
      else if(row&&s>0)this.cabinet(st.d+Math.round(o/6.2)*6.2+3.1,center,0)
      else if(s>0)this.cabinet(st.d+o,center,0)
      else for(const [w,q] of this.stacked?[[this.wall,1]]:[[this.wall,1],[this.farWall,-1]]){
        const [x]=wallRuns(this.form,this.a,this.z,st.d,w,q,this.c.dir).find(([,,a,z])=>st.d+o>=a&&st.d+o<z)!
        this.cabinet(st.d+o,x+q*.27,q)
      }
    }
    // The shop of Indeogwon stands on the platform towards Seoul.
    const shop=wallShops[stationKey(this.c.line.code,st.stop.code)]
    if(shop){
      const near=this.c.dir<0
      platformShop(b,st.d-42*this.c.dir,near?this.wall+1.08:this.farWall-1.08,f,shop)
    }
    if(finish?.vending&&!isle)for(const [w,q] of [[this.wall,1],[this.farWall,-1]] as const){
      const at=(near:number):[number,number]=>{
        const o=this.lockerBay(near)
        return [st.d+o,wallRuns(this.form,this.a,this.z,st.d,w,q,this.c.dir).find(([,,a,z])=>st.d+o>=a&&st.d+o<z)![0]]
      }
      const [d,x]=at(-35.4),[bank,wall]=at(-49.6),c=wall+q*.35
      this.vending(d,x+q*.42,-q,new T.Color(finish.vending).getHex())
      // Bottle bank with a glazed door, as at the Moran end of Sanseong.
      b.box('paint',bank,c,f+.98,.62,1.96,1.05,0x6d7264)
      b.box('glass',bank,c+q*.316,f+1.12,.012,1.42,.86,0x9fb0ad)
      for(const h of [.55,.95,1.35,1.75])b.box('base',bank,c+q*.312,f+h,.012,.03,.84,0xb9bdb6)
    }
  }
  private machines(){
    const paint=this.c.line.code==='Kc'?wallMachines[this.st.stop.code]:undefined
    if(!paint)return
    const d=this.st.d+this.lockerBay(38)
    for(const [x,q] of [[this.wall,1],[this.farWall,-1]])vendors(this.batch,d,x+q*.42,this.floor,q,2,paint)
  }
  /** Joint between two poster bays, clear of route maps and name boards. */
  private lockerBay(near:number){
    const first=-Math.floor((this.st.half-3)/4.7)
    const poster=(n:number)=>n!==0&&(n-first)%3!==1&&(n-first)%5!==2
    let best=near,least=Infinity
    for(let n=first;n<-first;n++){
      const o=(n+.5)*4.7,away=Math.abs(o-near)
      if(poster(n)&&poster(n+1)&&away<least)best=o,least=away
    }
    return best
  }
  /** Rescue equipment locker, a plain blue box about 2 m high. */
  private cabinet(d:number,x:number,s:number){
    const {batch:b,floor:f}=this,h=2.02,w=.5,l=.62
    if(/^K[78]$/.test(this.c.line.code)){
      // Lines 7 and 8 have a glazed case beside one blue end panel. The
      // label faces along the platform, as at Sangbong and Junggok.
      const u=s||1,q=x+u*.05,at=d-.62
      b.box('paint',at,q,f+1.04,.62,2.08,.26,0x1c4f9c)
      for(const o of [-1,1])b.plate('locker',at,q,f+1.3,.38,1.235,o<0?0:PI,.136)
      b.box('steel',d+.17,q,f+.96,.52,1.86,1.3,0xb9bdbd)
      b.box('rubber',d+.17,q,f+.04,.53,.08,1.32,0x3a3d40)
      for(const o of s?[u]:[-1,1]){
        b.box('base',d+.17,q+o*.262,f+1.38,.012,.82,1.16,0xe9e8e2)
        b.box('glass',d+.17,q+o*.264,f+.5,.012,.76,1.16,0x7f9391)
        for(const k of [-.29,.29])b.box('base',d+.17+k,q+o*.27,f+1.36,.006,.6,.42,k<0?0xcfe0c4:0xdcd3bd)
        b.box('paint',d+.17,q+o*.271,f+.94,.01,.09,1.16,0xb93a34)
      }
      return
    }
    b.box('paint',d,x,f+h/2,w,h,l,0x1c4f9c)
    b.box('rubber',d,x,f+.05,w+.01,.1,l+.01,0x23272b)
    for(const o of [-1,1])b.face('locker',d+o*(l/2+.006),x,f+1.3,.38,1.235,o<0?0:PI)
    if(s)b.face('locker',d,x+s*(w/2+.006),f+1.3,.38,1.235,s*HALF)
  }
  /** Stairs of Lines 7 and 8 stand open to the platform, against the wall. */
  private get openStairs(){return !!this.form?.ceiling&&/^K[78]$/.test(this.c.line.code)}
  private get onIsland(){return (this.side>0||this.isle)&&!this.single}
  /** Stairs climb in the middle of an island, else along the wall. */
  private get stairAxis(){
    if(this.openStairs&&!this.onIsland)return this.wall+this.lifts[0]*liftWidth-this.lean+this.stairWidth/2
    return this.single&&this.side>0?this.farWall-1.26:this.side>0?this.gap/2-(this.form?.lift==='one'?liftWidth/2:0):this.isle?sidingAt(this.c,this.st.d)/2:this.wall+(this.form?.flightGap??.44)+this.stairWidth/2
  }
  private get stairWidth(){
    const lift=!!this.form?.lift
    if(this.movingOnly)return 2*liftWidth+.12
    if(this.onIsland)return this.form?.flight?.[0]??this.form?.flightWidth??(lift?1.7:2.14)
    // Broad platforms fill the space behind the columns with a wide flight.
    const {width,row=2.35,flightWidth}=this.form??{}
    if(flightWidth!==undefined)return flightWidth
    const clear=width&&!this.single?clamp(width-row-1.06,1.64,lift?3.5:2.9):this.plainStairs
    const [inner,outer]=this.lifts
    return this.openStairs?(outer?clamp(width!-row-1.06,1.64,4.4):clear)+.44+this.lean-(inner+outer)*liftWidth:clear
  }
  /** Side platforms without a form of their own. In photographs 24855, 18750,
   * 20113 and 20119 the stairs take about half of the platform. Leave 2 m to
   * its edge, more beside a post, and stay behind a row of columns. */
  private get plainStairs(){
    if(this.single||this.side>0||this.isle||this.outdoor)return 1.64
    const posts=this.finish?.posts??'all',deep=-this.wall-this.edge
    return clamp(deep-(posts==='none'?2.6:posts==='foot'?3.1:3.41),1.64,2.9)
  }
  /** Escalators on the wall side of the stairs and on the platform side. */
  /** Middle of every door of a train that stands at the platform. */
  private get doorCentres(){
    const {t,c:{halfTrain}}=this
    return Array.from({length:t.count},(_,i)=>t.doors.map(dz=>this.st.d+halfTrain-(i+.5)*t.length-dz)).flat()
  }
  /** Two escalators take the place of the steps. */
  private get movingOnly(){return this.form?.lift==='only'&&!this.onIsland}
  private get lifts():[number,number]{
    const lift=this.form?.lift
    return !lift||this.movingOnly?[0,0]:this.onIsland?[lift==='one'?0:1,1]:lift==='pair'?[0,2]:[1,0]
  }
  /** A leaning wall leaves this much more room for the stairs. */
  private get lean(){return this.form?.tilt?leanDepth:0}
  /** Stairs down to another line, on islands between the two tracks only. */
  private get downStairs(){
    return this.side>0&&!this.single?transferOpening(this.form,this.st.d,this.c.dir,this.gap/2):undefined
  }
  /** Openings in the floor, also those beside the wall of a side platform. */
  private get pits():Pit[]{
    const {form,st,wall,farWall,c:{dir}}=this
    return [this.downStairs,...this.side<0?[pitAt(form,st.d,wall,1,dir),pitAt(form,st.d,farWall,-1,dir)]:[]].filter(p=>p!==undefined)
  }
  /** The same openings for `pierce`, up to the kerb of the shaft. */
  private get pitWells(){
    return this.pits.map(p=>({d:(p.from+p.to)/2,half:p.half+.1,run:(p.to-p.from)/2,x:p.x})).sort((p,q)=>p.d-q.d)
  }
  /** Centre and width of the opening in the ceiling, with the escalators. */
  private get stairWell():[number,number]{
    const [inner,outer]=this.lifts
    return [this.stairAxis+(outer-inner)*liftWidth/2,this.stairWidth+(inner+outer)*liftWidth]
  }
  /** Finish of the wall on the near side of the station or on the far one. */
  private wallLook(sign:number){
    const pattern=this.finish&&wallPattern(this.c.line.code,this.st.stop.code,sign>0?this.c.dir:-this.c.dir)
    return {detail:this.details[sign>0?0:1],pattern,kind:pattern?.wall??this.finish?.wall}
  }
  /** `turn` is -1 for the flight along the far wall, a mirror image. */
  private stairs(d:number,x:number,turn=1){
    const {batch:b,floor:f,y}=this
    const low=Math.ceil((y-f)/.157),count=this.hall?.flights[0].count??low
    const width=this.stairWidth,open=this.openStairs,kind=open?undefined:this.form?.flightKind
    // The board hangs under the ceiling at the foot of the stairs.
    const top=this.form?.ceiling?Math.min(y,f+this.form.height+.33):y
    const head=this.hall?f+count*.157:y
    if(kind)flightSides(b,kind,d,x,f,count,width)
    const moving=kind==='lift'||kind==='pair'
    if(!moving&&!this.movingOnly)for(let j=0;j<count;j++){
      const h=(j+1)*.157
      b.box('base',d+j*.292,x,f+h/2,width,h,.294,0xaaa49c)
      b.box('steel',d+j*.292-.132,x,f+h,width,.014,.048,0xc0b9aa)
      if(j%6===0)b.box('paint',d+j*.292-.112,x,f+h+.007,width,.014,.036,0xd9ad48)
    }
    const [own,span]=this.stairWell,axis=turn>0?own:this.wall+this.farWall-own
    if(open)for(const [i,o] of [-1,1].entries())for(let k=0;k<this.lifts[i];k++)
      escalator(b,d,x+turn*o*(width/2+(k+.5)*liftWidth),f,count)
    if(this.movingOnly)for(const o of [-1,1])escalator(b,d,x+o*liftWidth/2,f,count)
    // Broad flights on islands have a double rail down the middle.
    if(width>=2.4&&!moving&&!open&&this.onIsland)for(const q of [-.07,.07]){
      b.rod('steel',b.coord(d,x+q,f+.86),b.coord(d+count*.292,x+q,head+.86),.026,0xc9cbca)
      for(let j=0;j<=count;j+=6)b.pole('steel',d+j*.292,x+q,f+j*.157+.43,.018,.86,0xc4c6c4)
    }
    for(const o of [-1,1]){
      const xx=x+o*(width/2+(open?-.05:.057)),inset=open?0:o*.11
      if(kind){
        // Only the edge of the ceiling above the flight is closed.
        if(y-top>.02)b.box('paint',d+count*.146,x+o*(width/2+.06),(top+y)/2,.1,y-top,count*.305,0xb9b5ac)
        if(moving)continue
      }else if(open){
        // Only the opening through the ceiling is walled.
        if(y-top>.02&&(o*turn>0||this.onIsland))b.box('paint',d+count*.146,axis+o*(span/2+.05),(top+y)/2,.1,y-top,count*.305,0xb9b5ac)
        if(this.movingOnly)continue
        for(let j=1;j<count;j+=6)b.pole('steel',d+j*.292,xx,f+(j+1)*.157+.41,.02,.82,0xc4c6c4)
      }else{
        // The outside of the stair well carries the tiles of the platform wall.
        const tile=this.finish&&!this.outdoor?this.details[x>this.platformAxis?1:0].tile??this.survey.tile??this.palette[0]:undefined
        // Short lengths stay behind the tiles where the platform is curved.
        const parts=tile===undefined?1:4,part=count*.305/parts
        for(let i=0;i<parts;i++)b.box('paint',d+count*.146+(i-(parts-1)/2)*part,xx,(f+y)/2,.106,y-f,part,tile??0x8c8e8d)
        if(tile!==undefined&&this.finish){
          const face=xx+o*.064,l=count*.1525,mid=d+count*.146
          if(this.form?.coreShape==='stripes')stripeFlank(b,face,mid-l,mid+l,f,y)
          else b.sweep(this.wallFinish(),mid-l,mid+l,[[face,f],[face,y]],tile,finishPitch[`wall-${this.finish.wall}`])
          b.sweep('base',mid-l,mid+l,[[face+o*.006,f],[face+o*.006,f+.12]],0x2a2829)
        }
      }
      b.rod('steel',b.coord(d,xx-inset,f+.82),b.coord(d+count*.292,xx-inset,head+.82),.038,0xddd5c8)
      if(open)b.rod('steel',b.coord(d,xx,f+.5),b.coord(d+count*.292,xx,head+.5),.02,0xc4c6c4)
      else b.rod('strip',b.coord(d,xx-o*.059,f+.39),b.coord(d+count*.292,xx-o*.059,head+.39),.018,0xffe7ad)
    }
    if(open){
      const {detail,pattern,kind}=this.wallLook(turn),wall=kind?`wall-${kind}` as const:this.wallFinish()
      const tile=kind?finishPitch[`wall-${kind}`]:b.kit.tile[wall as keyof typeof b.kit.tile]
      stairWalls(b,{d,lo:axis-span/2,hi:axis+span/2,sides:this.onIsland?[-1,1]:[turn],door:this.onIsland?0:-turn,count:low,f,y,
        wall,tile,color:pattern?.tile??detail.tile??this.survey.tile??this.palette[0],origin:this.origin(tile)})
    }
    if(this.finish?.drum){
      // City Hall: brick column on a round of dark stone, 1.3 m across.
      const at=d-3.4,r=.65,head=this.form?.ceiling?Math.min(y,f+this.form.height+.06):y
      b.pole('paving',at,x,f+.006,r+.32,.012,0x4c4f52)
      b.pole('post-brick',at,x,(f+head)/2,r,head-f,this.survey.postColor??0x963d2b)
      b.pole('paint',at,x,f+2.3,r+.012,.24,parseInt(this.finish.drum.slice(1),16))
    }
    const board=Math.min(width,2.14)
    const middle=this.lifts[1]?axis:x
    b.box('rubber',d-.48,middle,top-.7,board+.29,.56,.14,0x22252a)
    b.plate(this.labels.exit,d-.48,middle,top-.7,board+.19,.51,0,.076)
    for(const o of [-1,1])b.box('steel',d-.48,middle+o*width*.35,top-.35,.04,.7,.04,0x8a8c8b)
  }
  private bench(d:number,x:number,s:number){
    const {batch:b,floor:f}=this
    const detail=this.details[x>this.platformAxis?1:0]
    if(this.finish?.stools&&this.side<0)return steelStools(b,d,x,f)
    if(this.finish?.seats&&this.side<0&&!this.outdoor){
      const back=(x>this.platformAxis?-1:1)*this.c.dir<0
      return bucketSeats(b,d,x,s,f,back&&this.finish.seatsBack||this.finish.seats,this.finish.ledge,this.finish.ledgeTop)
    }
    const station=stationKey(this.c.line.code,this.st.stop.code),slab=slabSeats[station]
    if(wallSeat(b,station,d,x,s,f))return
    if(slab!==undefined)return slabBench(b,d,x,f,slab)
    if((this.outdoor&&slabRoute(this.c.line.code)||this.c.line.code==='Kc')&&!detail.benchSeatCount)return slabBench(b,d,x,f,detail.bench??(this.c.line.code==='Kh'?0x9a5a35:undefined))
    if(this.finish?.slab)return slabBench(b,d,x,f,parseInt(this.finish.slab.slice(1),16))
    if(this.c.line.code==='K8'&&Number(this.st.stop.code)<810)return loopBench(b,d,x,f)
    if(uLineHall(this.c.line.code,this.st.stop.code))return uLineSeats(b,d,x,s,f)
    // Benches of the open stairs stand below their flights (ui-atrium.ts).
    if(this.hall?.open&&d>this.hall.well[0]&&d<this.hall.well[1])return
    if(this.c.line.code==='Kl')return uiBench(b,d,x,f,detail.bench)
    const count=detail.benchSeatCount??5,scale=count/5
    if(this.finish?.wood&&!detail.benchSeatCount){
      // Three varnished planks on a pair of steel frames. The back rail of
      // a wall bench is fixed to the tiles, an island bench has none.
      const wood=detail.bench??0x7d4526,wall=(this.mixed?x>gapAt(this.c,this.st.d):this.side<0||this.single)&&!this.outdoor
      for(const o of [-1,0,1])b.box('paint',d,x+o*.152,f+.432,.143,.06,1.86,wood)
      if(wall)b.box('paint',d,x+s*.44,f+.8,.04,.15,1.86,wood)
      for(const o of [-.62,.62]){
        for(const q of [-.17,.17])b.box('steel',d+o,x+q,f+.2,.05,.4,.05,0x74797b)
        b.box('steel',d+o,x,f+.05,.4,.05,.05,0x74797b)
      }
      return b.face('shadow',d,x,f+.03,1.3,3.1,0,0xffffff,-HALF)
    }
    for(let j=0;j<count;j++){
      const dz=d+(j-(count-1)/2)*.485
      b.box('paint',dz,x,f+.432,.446,.095,.45,detail.bench??(this.historic?0x975138:0x737f88))
      if(detail.forest)continue
      b.box('paint',dz,x+s*.232,f+.645,.077,.478,.45,detail.bench??(this.luxury?0x997d60:this.palette[2]),0,0,-s*.11)
      b.box('steel',dz,x+s*.23,f+.812,.085,.028,.432,0x979690)
    }
    for(const o of [-1,1]){
      b.box('steel',d+o*.86*scale,x,f+.236,.081,.43,.088,0x565d60)
      if(!detail.forest)b.box('steel',d+o*1.22*scale,x,f+.62,.43,.06,.042,0x6d7477)
    }
    b.box('steel',d,x,f+.362,.128,.07,2.35*scale,0x525b5f)
    b.face('shadow',d,x,f+.03,1.58,4.4*scale,0,0xffffff,-HALF)
  }
  private vending(d:number,x:number,s:number,body=0xf1efe9){
    const {batch:b,floor:f}=this
    const front=x-s*.384
    b.box('paint',d,x,f+.939,.73,1.86,1.15,body)
    b.box('rubber',d,x,f+.091,.736,.16,1.17,0x292f34)
    b.box('light',d,front,f+1.376,.038,.82,1.053,0xa9bdc9)
    b.box('strip',d,front,f+1.829,.059,.074,1.054,0x7a9aea)
    const rng=random(143)
    for(let j=0;j<3;j++){
      b.box('paint',d,front-s*.024,f+1+j*.235,.045,.06,1.05,0x3469ac)
      for(let i=0;i<10;i++){
        const dd=d+(i-4.5)*.098
        const col=[0x489c4d,0xbd3b20,0x426294,0xfbc467,0x865137,0xcfdaee][Math.floor(rng()*6)]
        b.pole('light',dd,front-s*.028,f+1.114+j*.235,.031,.151,col)
        b.box('light',dd,front-s*.053,f+1+j*.235,.02,.032,.055,0xedf7ee)
      }
    }
    b.box('glass',d,front-s*.065,f+1.39,.024,.78,1.064,0x869eb8)
    b.box('rubber',d,front,f+.33,.04,.234,.87,0x20242a)
    b.box('base',d+.29,front,f+.795,.065,.239,.28,0x485465)
    b.box('light',d+.29,front-s*.045,f+.811,.012,.065,.171,0x90d486)
  }
  private canopy(){
    if(this.nine||this.fit||this.fitted||this.gayang)return
    const {batch:b,side:s,st,a,z,gap,wall,farWall,y,edge:e}=this
    const {survey={}}=this
    const common=platformDetails(this.c.line.code,st.stop.code,0)
    const ceiling=common.ceiling??survey.ceiling??this.palette[3]
    const widths=farWall-wall
    const open=this.elevated&&!this.shibuya
    const ginza=st.stop.code==='G09',kyobashi=st.stop.code==='G10',tochomae=st.stop.code==='E28'
    if(this.outdoor){
      // A through-track fence has its own railing and no rear wall.
      const aprons=this.gyeongin?this.aprons.map(p=>({...p,fence:0})):this.aprons
      openStation(b,st,aprons,this.labels,this.floor,gap,
        (d,x,s)=>this.bench(d,x,s))
      this.hall=stationHall(st)
      for(const p of aprons)chains(b,st,p,this.floor)
      return
    }
    if(!this.shibuya){
      const roofMin=open&&!st.siding?Math.max(wall,-4.6):wall-.24,roofMax=open&&!st.siding?Math.min(farWall,gap+4.6):farWall+.24
      // The stairs to the ticket hall go through the ceiling.
      const well=this.hall?.well,holes=this.hall?hallHoles(this.hall):[]
      const lengths=(l:number,r:number)=>well&&holes.some(h=>l<h[1]&&r>h[0])?[[a,well[0]],[well[1],z]]:[[a,z]]
      const around=(l:number,r:number)=>{
        const out:[number,number][]=[]
        let from=l
        for(const [u,v] of [...holes].sort((p,q)=>p[0]-q[0])){
          if(v<=l||u>=r)continue
          if(u>from)out.push([from,u])
          from=v
        }
        if(r>from)out.push([from,r])
        return out
      }
      const sheet=(fn:(u:number,v:number,l:number,r:number)=>void)=>{
        if(!well)return fn(a,z,roofMin,roofMax)
        fn(a,well[0],roofMin,roofMax);fn(well[1],z,roofMin,roofMax)
        for(const [l,r] of around(roofMin,roofMax))fn(well[0],well[1],l,r)
      }
      sheet((u,v,l,r)=>b.sweep('cement',u,v,[[l,y+.24,.48],[(l+r)/2,y+.24,1],[r,y+.24,.48]],ceiling,2.3))
      // Keep the void between slats open. Cross rails complete the grid
      // only where the reference shows an egg-crate ceiling.
      const pitch=survey.mesh?.42:.21,form=this.form
      if(form?.ceiling)formCeiling(b,form,{a,z,f:this.floor,y,d:st.d,wall,farWall,gap,aprons:this.aprons,side:s,single:this.single,mixed:this.mixed,dir:this.c.dir,pits:this.pits,row:this.finish?.row===1,ceiling,
        doors:form.doorLamps?this.doorCentres:undefined,
        walls:this.details.map((v,i)=>(this.finish&&wallPattern(this.c.line.code,st.stop.code,i?-this.c.dir:this.c.dir))?.tile??v.tile??survey.tile??this.palette[0]),
        glow:this.finish?.ceiling??1,lights:survey.lights,columns:s>0?Math.max(.4,gap/2-this.edge-2.5):0,stairs:[st.d-9.5,...this.stairWell],
        openings:holes.length?{well:[st.d-9.8,well?.[1]??st.d-.1],spans:holes}:undefined})
      if((survey.mesh||survey.louver)&&!form?.ceiling){
        for(let x=roofMin;x<roofMax;x+=pitch){
          const panel=this.details?.[x>this.platformAxis?1:0].ceiling??ceiling
          const right=Math.min(roofMax,x+(survey.mesh?.036:.065))
          for(const [u,v] of lengths(x,right))b.sweep('base',u,v,[[x,y+.19,.45],[x,y+.043],[right,y+.043],[right,y+.19,.45]],panel,1,4.2)
        }
        if(survey.mesh)for(let d=a;d<z;d+=pitch)
          for(const [l,r] of well&&d>well[0]&&d<well[1]?around(roofMin,roofMax):[[roofMin,roofMax]])
            b.box('base',d,(l+r)/2,y+.11,r-l,.14,.036,ceiling)
      }else if(bareSlab(this.c.line.code,st.stop.code)){
        sheet((u,v,l,r)=>b.sweep('base',u,v,[[l,y+.043],[r,y+.043]],ceiling,1,4.2))
        slabServices(b,st.stop.code,this.aprons,y,lengths)
      }else if(this.finish)sheet((u,v,l,r)=>b.sweep('ceiling-panel',u,v,[[l,y+.043,this.finish!.ceiling],[r,y+.043,this.finish!.ceiling]],ceiling,finishPitch['ceiling-panel'],4.2,undefined,undefined,false,undefined,this.origin(finishPitch['ceiling-panel'])))
      else{
        const div=ginza?1.44:kyobashi?1.16:this.luxury?.207:this.metal?.38:.56
        for(let x=roofMin;x<roofMax;x+=div){
          const panel=this.details?.[x>this.platformAxis?1:0].ceiling??ceiling
          b.sweep('base',a,z,[[x,y+.1,.6],[x,y+.043],[x+div*(ginza||kyobashi?.992:.88),y+.043],[x+div,y+.107,.5]],ginza?0x202026:this.luxury?0xa69f8e:panel,1,4.2)
        }
      }
      const fallback=common.beam??survey.beam??(ginza?0x343336:this.metal?0x77838a:0x858478)
      const near=this.details?.[0].beam??fallback,far=this.details?.[1].beam??fallback
      const spans=near===far?[[roofMin,roofMax,near]]:[[roofMin,this.platformAxis,near],[this.platformAxis,roofMax,far]]
      // Seoul's suspended ceilings hide the beams, except where seen.
      const beams=!this.finish||survey.mesh||survey.louver||
        [common,survey,...this.details??[]].some(p=>'beam' in p&&p.beam!==undefined)
      for(let d=a;d<z;d+=2.8){
        if(beams)for(const [left,right,beam] of spans)
          for(const [l,r] of well&&d>well[0]&&d<well[1]?around(left,right):[[left,right]])b.box('steel',d,(l+r)/2,y-.037,r-l,.137,.082,beam)
        if(ginza||kyobashi){
          for(const x of [e+.96,gap-e-.96]){
            b.box('paint',d,x,y-.205,2.12,.203,2.789,ginza?0xe5d8ba:0xf2e4d3)
            b.pole('rubber',d,x,y-.308,.182,.024,0x3d3d3e)
            b.pole('lamp',d,x,y-.328,.132,.029,0xffefd2)
            if(kyobashi){
              b.box('rubber',d+.92,x,y-.311,1.32,.05,.297,0x262521)
              for(let j=0;j<6;j++)b.box('steel',d+.81+.044*j,x,y-.339,1.32,.03,.013,0x938c7f)
            }
          }
        }
        if(open)b.box('steel',d,(roofMin+roofMax)/2,y-.116,widths,.19,.18,0x665e54)
      }
    }else{
      const arch:ProfilePoint[]=[]
      for(let i=0;i<=32;i++){
        const t=i/32
        const x=wall+t*widths
        const h=4.67+Math.pow(Math.sin(PI*t),.54)*3.04+.79*Math.abs(Math.sin(t*2*PI))
        arch.push([x,h])
      }
      b.sweep('porcelain',a,z,arch,0xfdffff,3.6,3)
      for(let d=a;d<z;d+=2.8)for(let i=1;i<arch.length;i++){
        const [x0,y0]=arch[i-1],[x1,y1]=arch[i]
        b.rod('paint',b.coord(d,x0,y0-.14),b.coord(d,x1,y1-.14),.11,0xf4f6f6,.31)
      }
    }
    const formed=!!this.form?.ceiling
    const lightY=this.shibuya?5.46:y-(ginza||kyobashi?.356:.26)
    const xs=formed?[]:this.stacked?[s*(e+.72),s*(e+2.87)]:[s*(e+.72),s*(e+2.87),gap-s*(e+.72),gap-s*(e+2.87)]
    if(s>0&&!formed)xs.push(gap/2)
    if(ginza||kyobashi)xs.splice(0,xs.length,e+.115,gap-e-.115,...(kyobashi?[gap/2]:[]))
    // Replace the default rows with fixtures on the actual platform.
    // A narrow island cannot fit separate central and inner rows.
    if((survey.lights||this.details?.some(p=>p.lights))&&this.aprons.length&&!formed){
      xs.length=0
      for(const {left,right} of this.aprons){
        const width=right-left
        if(width>3.2)xs.push(left+.92,right-.92)
        if(width<=3.2||width>7.2)xs.push((left+right)/2)
      }
    }
    const firstLamp=st.d-Math.floor((st.half-1.4)/2.8)*2.8
    const {hall}=this
    const wellAt=(d:number,x:number)=>!!hall&&d>hall.well[0]-1.3&&d<hall.well[1]+1.3&&
      hallHoles(hall).some(([l,r])=>x>l-.09&&x<r+.09)
    for(const x of xs){
      const detail=this.details?.[x>this.platformAxis?1:0]
      // The four open Ui stations carry tubes and panels (photographs 7184, 7188).
      const doors=Math.min(Math.abs(x-s*e),Math.abs(x-gap+s*e))<1.2
      const lights=hall?.open?undefined:survey.edgeStrip&&doors?'line':detail?.lights??survey.lights
      // Yangjae has round downlights over the doors, with cross strips
      // confined to the corridor behind the columns.
      if(detail?.forest&&Math.abs(x-(x>this.platformAxis?gap:0))<e+1.2){
        for(let d=firstLamp;d<z-1.16;d+=2.8){
          b.pole('steel',d,x,lightY+.088,.119,.145,0xb6b3ab)
          b.pole('lamp',d,x,lightY,.098,.033,0xfffdf6)
          if(d+1.4<z-.16)b.pole('steel',d+1.4,x,lightY+.047,.102,.081,0x888680)
        }
        continue
      }
      if(lights&&lights!=='line'){
        // Keep fixtures just below the structural cross beams.
        for(let d=firstLamp;d<z-1.16;d+=2.8){
          if(wellAt(d,x))continue
          if(lights==='disc'){
            b.pole('steel',d,x,lightY+.084,.243,.15,0x767c80)
            b.pole('lamp',d,x,lightY,.214,.034,0xe8f0ff)
          }else{
            const [w,l]=lights==='panel'?[.59,.59]:lights==='along'?[.3,1.2]:[1.18,.15]
            b.box('steel',d,x,lightY+.084,w+.074,.15,l+.074,0x767c80)
            b.box('lamp',d,x,lightY,w,.034,l,0xe8f0ff)
          }
        }
        continue
      }
      if(this.c.line.code==='Kl'){
        // Only the row beside the doors runs through (ui.ts).
        const doors=Math.min(...[0,gap].map(q=>Math.abs(x-q)))<e+1.4
        uiLamps(b,a,z,firstLamp,x,lightY,doors,st.stop.code==='S120',
          hall&&wellAt(hall.well[0],x)?[hall.well[0],hall.well[1]]:s<0&&Math.abs(x-wall)<2.1&&!uiOpening(this.c,st,1)?[st.d-10,st.d-3.2]:undefined)
        continue
      }
      for(const [u,v] of hall&&wellAt(hall.well[0],x)?[[a,hall.well[0]],[hall.well[1],z]]:[[a,z]])b.sweep('steel',u,v,[[x-.145,lightY-.035],[x-.145,lightY+.091],[x+.145,lightY+.091],[x+.145,lightY-.035]],0x7b8081)
      for(let d=firstLamp;d<z-1.16;d+=2.8){
        if(wellAt(d,x))continue
        b.box('lamp',d,x,lightY,.182,.072,lights==='line'||ginza||tochomae?2.792:this.luxury?2.738:2.46,ginza||kyobashi?0xffebcf:this.luxury?0xffedc8:0xdbeaff)
        if(lights!=='line')b.box('base',d+1.25,x,lightY-.013,.207,.085,.017,0x52565a)
      }
    }
    // Air outlets in the flat ceilings that have no form of their own, between
    // the lamps by the doors and the next row.
    const vents=!formed&&this.finish&&this.form?.vents
    if(vents)for(const {left,right} of this.aprons)for(const x of [left+1.9,right-1.9]){
      const edge=x<(left+right)/2?left:right
      if(right-left<3||Math.min(Math.abs(edge),Math.abs(edge-gap))>e+.4)continue
      for(let d=firstLamp+1.4;d<z-1;d+=8.4)if(!wellAt(d,x))airOutlet(b,vents,d,x,y+.043)
    }
    if(!ginza&&!kyobashi)for(const x of this.stacked?[-s*1.2]:[-s*1.2,gap+s*1.2]){
      for(let i=0;i<4;i++){
        const xx=x+i*.13
        b.sweep('steel',a,z,[[xx-.04,y-.24],[xx,y-.292],[xx+.046,y-.244],[xx+.04,y-.167],[xx-.04,y-.167]],i===0?0x91665c:0x77706a,1,3.3)
      }
      for(let d=a+2;d<z;d+=4.2){
        b.box('steel',d,x+.15,y-.318,.69,.065,.08,0x414447)
        // Unbroken over the doors at Hongik University and Sogang University.
        b.box('strip',d,x-.28,y-.182,.089,.08,this.c.line.code==='Kc'&&/^K31[34]$/.test(st.stop.code)?4.2:2.2,0xd9e9fb)
      }
    }
    // Suspended station boards and real connection colours.
    let j=0
    // Signs and their paired indicators hang between the 6.2 m pillar
    // centres. A cumulative phase error previously intersected end pillars.
    for(let bay=st.d+1.97-Math.floor((st.half+.6)/12.4)*12.4;bay<z-3.1;bay+=12.4,j++){
      // Move the sign above the stair opening to the clear bay between
      // the two preceding columns. Only its approach face points to the exit.
      const guide=bay>=st.d-11.8&&bay<st.d+1?this.labels.gangnamGuide:undefined
      const d=guide?st.d-15.5:bay
      // Clear the 0.31 m deep screen-door heads, including the frame.
      const x=s*(e+(this.labels.header?1.67:1.49))
      const h=Math.min(3.96,this.floor+2.57)
      const korea=!!this.labels.header
      if(korea&&d>=st.d-11.8&&d<st.d+1)continue
      if(this.gangnam&&Math.abs((d-st.d)*this.c.dir+46.5)<25)continue
      const exit=!korea&&j%3===2
      const key=exit?this.labels.exit:this.labels.platform
      const width=exit?2.08:2.54
      if(this.c.line.code==='Kl'){
        // Slim enough to hang clear of the lamps (964, 965).
        const left=s*this.c.layoutSign(d)>0,other=this.labels.farPlatform??key
        b.box('rubber',d,x,h+.08,2.3,.34,.07,0x232427)
        b.plate(left?key:other,d,x,h+.08,2.28,.32,0,.037)
        b.plate(left?other:key,d,x,h+.08,2.28,.32,PI,.037)
        for(const off of [-.95,.95])b.box('steel',d,x+off,(y+h+.2)/2,.022,y-h-.2,.022,0x2f3236)
      }else{
      b.box('rubber',d,x,h,width,.578,.14,0x343a3f)
      // The train is on the left of the near face where the platform is on the right.
      const pair=exit?undefined:s===this.side?this.labels.hubs?.near:this.labels.hubs?.far,left=s*this.c.layoutSign(d)>0?0:1
      b.plate(guide??pair?.[left]??key,d,x,h,width-.097,.494,0,.076)
      b.plate(pair?.[1-left]??key,d,x,h,width-.097,.494,PI,.076)
      for(const off of [-.76,.76]){
        b.box('steel',d,x+off,(y+h)/2,.035,y-h,.035,0x7f888b)
      }
      }
      if(!guide&&j%3===0){
        const single=singleBoard(this.c.line.code,st.stop.code)
        const screen=single?1.19:2.38,hanger=single?.36:.72
        b.box('rubber',d+2.15,x,h,screen+.08,korea?.75:.657,.17,0x131719)
        b.plate(this.labels.led,d+2.15,x,h,screen,korea?.67:.593,0,.092)
        b.plate(this.labels.led,d+2.15,x,h,screen,korea?.67:.593,PI,.092)
        for(const off of [-hanger,hanger])b.box('steel',d+2.15,x+off,(y+h)/2,.038,y-h,.038,0x8c9194)
      }
      if(this.historic){
        b.pole('lamp',d+1.8,x+s*.69,3.91,.169,.52,0xff5621)
        for(const t of [-1,1])b.pole('base',d+1.8,x+s*.69,3.91+t*.28,.14,.067,0x302623)
      }
      if(this.luxury&&!ginza){
        for(let k=0;k<20;k++){
          const theta=k*PI/10,end=theta+PI/10
          const radius=.81,dd=d+4.4,xx=s*(e+1.79)
          b.rod('strip',b.coord(dd+radius*Math.cos(theta),xx+radius*Math.sin(theta),lightY-.3),
            b.coord(dd+radius*Math.cos(end),xx+radius*Math.sin(end),lightY-.3),.044,0xffe5bb)
        }
      }
    }
  }
  private ends(){
    const {batch:b,a,z,st,c,side,edge,gap,wall,y,floor}=this
    const x=side*(edge+.29)
    for(const d of [a,z]){
      gateOfTunnel(b,d,this.hall&&d>this.hall.a-.5&&d<this.hall.z+.5?this.hall.y-.05:undefined)
      const dir=d===z?-1:1
      const endWidth=side>0?gap-edge*2:-wall-edge
      const center=side>0?gap/2:(wall-edge)/2
      if(this.gayang)continue
      // Loops run past outside the platform of an express. Close off the
      // platforms only.
      const loops=!this.elevated&&(sidingAt(c,st.d)<0||this.mixed||st.siding==='middle'||!!this.loop)
      if(loops)for(const [i,p] of this.aprons.entries()){
        b.box('cement',d,(p.left+p.right)/2,(y+floor)/2,p.right-p.left,y-floor+(i?0:.25),i?.22:.28,i?0x878580:0xa4a8a7)
      }else if(!this.elevated){
        b.box('cement',d,center,(y+floor)/2,endWidth,y-floor+.25,.28,0xa4a8a7)
        b.box('rubber',d+dir*.142,center,floor+1.04,1.22,2.15,.047,0x393e3d)
        b.box('paint',d+dir*.193,center,floor+1.04,1.093,2.06,.069,0x787e7e)
        b.box('glass',d+dir*.24,center,floor+1.51,.81,.54,.024,0x474a47)
        b.box('light',d+dir*.24,center,floor+2.34,.5,.23,.041,0x45bd8b)
        if(side<0&&!this.stacked)b.box('cement',d,gap-center,(y+floor)/2,endWidth,y-floor,.22,0x878580)
      }else if(!this.outdoor){
        b.box('steel',d,center,floor+.65,endWidth,1.22,.1,0x76777b)
      }
      if(this.customAprons||c.line.code==='Kk'||c.line.code==='K1'&&st.stop.code==='142')continue
      const marker=side*(edge+.36)
      for(const x of this.stacked?[marker]:[marker,gap-marker]){
        b.pole('paint',d+dir*.5,x,floor+1.32,.054,2.62,0x777875)
        for(let j=0;j<5;j++)b.pole('paint',d+dir*.5,x,floor+.5+j*.34,.061,.16,0xffb535)
      }
    }
    if(c.line.code.startsWith('K'))return
    const at=st.d+c.halfTrain+2.7
    b.box('steel',at,x,1.91,.044,1.75,.045,0x625f56)
    b.box('base',at,x,2.602,.44,.443,.08,0x262729)
    b.face(this.labels.stop,at-.044,x,2.602,.407,.407,0)
    for(const o of [-1,1]){
      const d=at-2.7+o*.15
      b.box('light',d,0,.01,.96,.008,.087,0xffbd36)
    }
  }
  update(open:number,elapsed=0,position?:number){
    if(this.gayang)updateGayang(this.batch,elapsed)
    if(position!==undefined&&this.labels.indicator)this.labels.updateGuide(position,open,elapsed)
    if(Math.abs(open-this.last)<.0001)return
    const distance=open*Math.max(.93,this.t.doorWidth*.5+.17)
    this.slideA.slide(-distance);this.slideB.slide(distance)
    this.steps.slide(Math.min(open*4,1)*.49)
    this.last=open
  }
  dispose(){
    this.jobs.length=0
    this.group.removeFromParent();this.labels.dispose()
    this.shaft?.dispose();this.upstairs?.dispose()
    this.batch.dispose();this.slideA.dispose();this.slideB.dispose();this.steps.dispose()
  }
}
