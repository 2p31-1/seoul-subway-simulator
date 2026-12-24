import * as T from 'three'
import {elevated,lineTwoHall} from './stations/line2-finish.ts'
import {eastGirders,hazardBand,shedGirders} from './stations/line2-viaduct.ts'
import {seongsuBands} from './seongsu.ts'
import type {Course,Platform} from '../course.ts'
import {smoothstep} from '../lines.ts'
import {grassEdge,grassEdgeAt} from './open-bank.ts'
import {random,type Batch,type ProfilePoint} from './geometry.ts'
import {grassClump,verge,vergeLand} from './verge.ts'
import {tree} from './seoul-facades.ts'
import {oksuOffset} from './oksu-bank.ts'
import {underTruss} from './gyeongchun-spans.ts'
import {konkuk,hallHalf,hallBase} from './konkuk.ts'
import {stairHoles} from './platform-access.ts'

// OpenStreetMap contributors, South Korea extract (Dec 2026). Both ends
// of each bridge run in metres on the same grid as scripts/seoul/extract.py.
// Selected where the old slab had no support or a high valley exceeded the
// standard bank. Way IDs identify a member of each contiguous bridge run.
// The 4 m samples, widths, pier spacing and abutments are visual estimates.
type Ends=[x:number,z:number,u:number,v:number]
// The Gyeongui viaducts between Wollong and Unjeong and the bridge at Neunggok,
// also under the trains for Seoul Station.
const gyeongui:Ends[]=[
  [-16817,-24045,-17907,-22261], // 월롱
  [-18061,-22178,-18824,-21485], // 금촌
  [-18647,-20269,-18513,-19987], // 금릉
  [-18275,-18736,-18289,-18698], // 금릉
  [-16818,-31322,-16819,-31272], // 문산
  [-16197,-26150,-16254,-25979], // 파주 광탄천로
  [-14780,-7169,-14768,-7142], // 대곡
]
const anchors:Record<string,Ends[]>={
  // Bridge ways of the Gyeongwon Line, joined where they meet end to end.
  K1:[
    [8353,-58589,8321,-57647], // 연천 남쪽, 차탄천교까지 이어진 두 다리
    [8586,-47768,8131,-47250], // 1062575587 청산
    [7193,-44553,7289,-42195], // 1062575584 소요산
    [6811,-41393,6696,-41052], // 동두천 북쪽
    [6851,-39746,6386,-26194], // 625355012 보산, 471514877 지행, 471514866 덕정, 517514325·470334324 덕계
    [6435,-24465,5996,-19397], // 625355005 양주, 455955690·707156714 녹양·가능
    [6085,-16352,6159,-15598], // 455630445 망월사
    [6085,-15165,6034,-14849], // 망월사 남쪽
    [6045,-13275,5853,-11668], // 455506460 도봉
    [5853,-11428,5875,-11109], // 701287773 방학
    [7905,-52135,8038,-51510], // 1092503027 전곡
    [8538,-49573,8544,-48957], // 833772413 청산
  ],
  K1S:[
    [-5481,17275,-5406,17393], // 476901952 안양
    [5160,40538,5734,41923], // 549101467 세마
    [7330,52013,7327,52040], // 964852824 진위
    [7158,52659,7143,52709], // 769818419 송탄
    [7031,53043,7008,53111], // 769818405 송탄
    [14984,80133,14986,80145], // 770547916 두정
    [14668,84487,14152,84751], // 488291736 봉명
    [12921,85551,12260,85851], // 쌍용
    [11522,85830,10720,85992], // 아산
    [10002,86140,7037,87289], // 112552721 탕정
    [6215,87706,4724,88229], // 배방 남쪽
    [2890,87298,765,86850], // 624231895 온양온천
    [523,86878,-704,87545], // 602604448 온양온천
  ],
  K2:[
    [5798,1105,11172,5591], // 625534094 구의
    [-4716,8917,-7550,7252], // 640443230 구로디지털단지
    [-7037,4060,-5819,2123], // 640443224 당산
  ],
  K2S:[
    [6813,2334,6644,1402], // 619733912 성수
  ],
  K3:[
    [-14949,-7320,-14582,-7258], // 351653764 대곡
    [-13891,-7461,-13883,-7470], // 1225419199 대곡
    [-12007,-9534,-11740,-9984], // 351653765 원당
    [-6567,-9363,-5268,-8510], // 635106272 지축
    [3430,2509,4143,3911], // 352670190 옥수
  ],
  K4:[
    [17769,-14900,16190,-13972], // 850710257 오남
    [9079,-11759,5671,-9535], // 468599630 노원
    [464,5449,303,7166], // 65370644 동작
    [-2813,21980,-4256,23274], // 156815572 산본
    [-4500,23506,-4808,24700], // 226702957 수리산
    [-6971,28678,-7535,28909], // 226702969 반월
    [-7902,29035,-8159,29123], // 58603681 반월
    [-9797,29218,-10691,28832], // 58548722 상록수
    [-11335,28015,-11354,27995], // 58548716 한대앞
    [-11517,27860,-11520,27858], // 58548718 한대앞
    [-11732,27789,-15324,27162], // 654087839 고잔
    [-15688,26970,-15699,26966], // 774616859 초지
    [-16960,26392,-16991,26374], // 848345074 안산
    [-18792,25250,-18796,25248], // 774616851 신길온천
    [-19332,24784,-19355,24738], // 196292944 신길온천
    [-19574,24329,-21210,23559], // 553277312 정왕
  ],
  K6:[
    [10663,-5368,10701,-5354], // 769802929 신내
    [10812,-5310,10816,-5308], // 887778001 신내
    [10883,-5282,10942,-5257], // 887778003 신내
  ],
  K7:[
    [6415,-14522,6026,-14082], // 455642423 도봉산
    [8131,3048,7447,4844], // 787102146 자양
  ],
  Ka:[
    [-21128,-597,-21059,-559], // 95322345 계양
  ],
  Kb:[
    [-30913,-3208,-29251,-3451], // 1054178840 왕길
    [-26793,-1105,-26586,1292], // 1054178845 검암
    [-20540,13122,-19594,13197], // 1054178850 인천대공원
  ],
  // Bridge ways measured along the line in steps of ten metres. The cab view
  // xd6NO3G6Lh8 shows the Gyeongchun ones. Spans on low embankments, where the
  // rails lie less than 2.4 m above the modelled ground, are left out.
  Kc:[
    ...gyeongui,
    [-10954,-5025,-10780,-4859], // 강매
    [-10665,-4779,-10532,-4709], // 강매
    [15486,-4386,15505,-4392], // 구리 미금로
    [18101,-5364,18169,-5343], // 백운천교 도농
    [19021,-4448,19044,-4415], // 도농
    [19599,-3116,19610,-3089], // 양정
    [19660,-2980,19674,-2953], // 양정
    [19990,-2608,20080,-2545], // 양정
    [20692,-2123,20708,-2112], // 덕소로
    [20948,-1945,21005,-1904], // 월문천
    [22288,-844,22327,-698], // 도심
    [22461,-226,22477,-179], // 도심
    [22989,1148,23001,1176], // 도심
    // The valley east of the long bore is a bank with one road under it.
    [28824,957,28844,967], // 운길산로
    [29060,1085,29271,1205], // 팔당
    [29406,1280,29686,1437], // 운길산
    [30605,1964,30642,1986], // 운길산
    [31299,2376,31358,2413], // 양수
    [33237,3122,33312,3149], // 양수
    [35061,4703,35190,4906], // 신원
    [35740,5605,35836,5658], // 신원
    [38293,5264,38403,5248], // 국수
    [45138,7652,45154,7677], // 오빈 마유산로
    [49739,10690,49769,10695], // 양평
    [57232,9654,57280,9690], // 용문 송현천
  ],
  KcS:[
    ...gyeongui,
    [-10619,-4789,-10514,-4728], // 강매
    [-5453,-244,-5374,-200], // 가좌
    [-4401,292,-4387,307], // 가좌 연희로
  ],
  KcD:[
    [-20565,-35787,-20606,-35790], // 임진강
    [-21202,-35921,-21925,-36128], // 678444619 임진강
  ],
  // The Suin Line outside the shared Ansan section, split at the platforms.
  Kd:[
    [-10422,32588,-10518,32440], // 833822483 사리
    [-10819,31959,-10824,31948], // 843904508 사리
    [5691,-776,5656,-719], // 405430943 청량리~왕십리
    [5643,-698,5577,-591], // 405430941 청량리~왕십리
    [5278,-13,5278,25], // 778783891 청량리~왕십리
    [-2421,36043,-2785,35925], // 833822473 어천
    [-4683,35477,-4750,35465], // 843904533 어천
    [-5678,35258,-6040,35093], // 833822476 어천
    [-6161,35036,-6372,34940], // 833822476 어천
    [-8814,33414,-10286,32781], // 833822481 사리
    [-20465,19826,-20763,19390], // 626070231 월곶
    [-20843,19283,-20992,19088], // 626070231 월곶
    [-20991,19089,-21570,18358], // 603285534 소래포구
    [-21683,18286,-22356,18302], // 603285534 소래포구
    [-22355,18302,-22516,18337], // 625745851 인천논현
    [-22647,18365,-22804,18400], // 625745851 인천논현
    [-22803,18400,-23755,18273], // 625745854 호구포
    [-23870,18204,-24297,17967], // 625745854 호구포
    [-24651,17793,-24728,17750], // 625745838 호구포
    [-24929,17617,-24941,17608], // 846859473 호구포
    [-25171,17430,-25208,17401], // 625745842 남동인더스파크
    [-25482,17188,-25693,17023], // 459515353 원인재
    [-25886,16871,-25917,16847], // 626070256 연수
  ],
  Ke:[
    [-38367,4731,-38439,4799], // 227332898 영종
    [-38732,5072,-38775,5113], // 316419048 영종
  ],
  Kf:[
    [14341,-9020,15554,-9488], // 456603918 퇴계원
    [15758,-9571,15798,-9588], // 456603923 퇴계원
    [16560,-9930,16580,-9933], // 456603925 사릉
    [17150,-9770,17221,-9718], // 456603931 사릉
    [27541,-10045,27708,-9949], // 203125347 천마산
    [27801,-9903,27964,-9836], // 203125345 천마산
    [28520,-9710,29122,-9664], // 203125342 마석
    [35008,-11950,35343,-12365], // 182491024 대성리
    [37804,-17706,38322,-18017], // 273294917 청평
    [38920,-18372,39417,-18671], // 272839892 청평
    [40100,-19080,40570,-19362], // 272838023 청평
    [57573,-26592,58488,-26628], // 1390980216 강촌
    [64102,-27158,64681,-27622], // 583675701 김유정
    [11080,-5263,11251,-5811], // 신내2고가 신내
    [11804,-6878,12051,-7447], // 도촌고가 신내
    [12125,-7666,13147,-8434], // 갈매고가 갈매
    [13301,-8516,13429,-8585], // 갈매고가 별내
    [14085,-8921,14189,-8961], // 퇴계원2고가 별내
    [18460,-8319,18605,-8034], // 배양고가교 사릉
    [19136,-7724,19661,-7785], // 사릉
    [20142,-7889,20204,-7902], // 금곡제2교 사릉
    [20355,-7934,20603,-7995], // 금곡제2교 금곡
    [21611,-9038,21642,-9078], // 금곡
    [21679,-9125,21912,-9360], // 금곡
    [22427,-9600,23471,-9679], // 평내고가 금곡
    [23645,-9689,23679,-9691], // 평내고가 평내호평
    [31836,-10568,31869,-10590], // 마석
    [34559,-11768,34625,-11791], // 구암고가교 마석
    [35810,-14170,35970,-14471], // 원대철교 대성리
    [36411,-16400,36441,-16463], // 머내교 대성리
    [37307,-17405,37358,-17436], // 소석교 대성리
    [41588,-21954,41701,-22120], // 상천1교 청평
    [42308,-22785,42345,-22801], // 상천3교 상천
    [45370,-25568,45475,-25689], // 상천
    [51269,-29537,51408,-29574], // 굴봉산
    [52649,-29814,53942,-29406], // 굴봉산
    [54113,-29374,55162,-29115], // 백양리
    [55550,-28690,55588,-28619], // 백양리
    [61589,-26754,61818,-26764], // 강촌
    [63414,-26877,63539,-26911], // 강촌
    [66551,-30351,66825,-31806], // 정족고가 김유정
    [66806,-32015,66796,-32074], // 김유정
    [66726,-32415,66003,-33031], // 춘천고가 김유정
    [65876,-33117,65182,-33953], // 춘천고가 남춘천
    [65147,-34089,65026,-34587], // 남춘천
  ],
  KfG:[
    [8132,-3804,8155,-3788], // 425322312 상봉
    [8178,-3772,9066,-3326], // 404546111 상봉
  ],
  Kg:[
    [6193,29541,6177,29523], // 549032653 광교
    [5963,29357,5936,29340], // 669314229 광교
  ],
  // The whole Gyeonggang line. Ways that run through a platform stop at its
  // ends. The Chowol viaduct (200 m in OSM) starts once the climb out of the
  // station cutting is clear of the model's ground.
  Kh:[
    [38060,28710,38063,28718], // 584256501 신둔도예촌
    [38134,28942,38157,29015], // 584256498 신둔도예촌
    [38187,29110,38228,29232], // 584256491 신둔도예촌
    [41317,33489,42800,33694], // 584256475 이천
    [43184,33815,43385,33914], // 584256470 부발
    [19840,17519,19862,17504], // 584256567 삼동
    [19983,17419,20052,17369], // 584256567 삼동
    [24138,18435,24271,18509], // 584256556 경기광주
    [24401,18580,24967,18887], // 584256556 경기광주
    [28753,21537,30361,22408], // 584256547 초월
    [31115,22942,32487,23892], // 589046336 곤지암
    [32626,23940,32743,23981], // 628199063 곤지암
    [33462,24194,33868,24298], // 584256519 곤지암
    [40232,33495,40269,33496], // 584256477 이천
    [44573,34176,44782,34101], // 584256465 부발
    [46159,33597,46433,33499], // 584256459 부발
    [46985,33282,47264,33140], // 584256461 부발
    [47759,32882,47822,32847], // 589046368 부발
    [48318,32472,48387,32408], // 589031156 부발
    [48691,32116,48704,32103], // 589046372 부발
    [50931,30273,51670,30204], // 589031149 세종대왕릉
    [52464,30231,52531,30233], // 589031140 세종대왕릉
    [56365,31170,56763,31310], // 584356914 여주
  ],
}

// Project the abutments onto the chosen local or express road. Opposite
// platform stopping points can differ by more than an entire train length.
function project(c:Course,x:number,z:number){
  const path=c.track.path
  let best=45*45,at:number|undefined
  for(let i=1;i<path.length;i++){
    const [a,b,d]=path[i-1],[u,v,s]=path[i],dx=u-a,dz=v-b
    const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
    const r=(a+dx*t-x)**2+(b+dz*t-z)**2
    if(r<best){best=r;at=d+t*(s-d)}
  }
  return at
}

// OpenStreetMap railway=rail, bridge=yes. Distances are projections
// onto the two game paths relative to the stop, positive towards Jipyeong.
// Spans are estimates from
// BR2al-OK2RI (00:55–01:30, 02:35–03:55, 07:25–07:55).
const approaches:[station:string,west:number,east:number,span:number][]=[
  ['K114',-165,199,27],     // 405486066, 405486063 Oksu
  ['K118',541,1035,29],     // 405047362 Hoegi
  ['K119',-711,-328,35],    // 1540099750 Hancheon
  ['K119',-185,400,27],     // 405047359, 404546104
  ['K123',-1034,-232,26],   // 404546067, 404546064 Guri
  ['K123',-198,-44,26],     // 1414146921/3 after the 33 m bank 404546063/624113704
  ['K123',376,641,33],      // 404228929 Wangsucheon
  ['K125',-1226,-1053,29],  // 404227939 Bongducheon
  ['K125',-122,188,27],     // 404084112 Sampae
  ['K127',-171,707,28],     // 403212908, 403212906 Dogok
  ['K128',-2044,-1786,29],  // 403212874
  ['K131',-981,-687,33],    // 398965987
  ['K133',521,944,30],      // 400290742
  ['K134',120,978,32],      // 400404647
  ['K135',1211,2077,31],    // 400419512
  ['K136',1182,1933,32],    // 400419537
  ['K137',-1131,-577,31],   // 400419554
  ['K137',1008,1353,31],    // 335212752
  ['K138',-711,-640,35],    // 403234816
]

// A specified span selects the custom Jungang section in jungang.ts.
type Deck={a:number,z:number,span?:number}
const decks=new WeakMap<Course,Deck[]>()
export function railDecks(c:Course){
  let result=decks.get(c)
  if(result)return result
  result=[]
  const key=c.line.code
  if(key==='Kc'||key==='Kf')for(const [code,west,east,step] of approaches){
    const st=c.stations.find(s=>s.stop.code===code)
    if(!st)continue
    const x=st.d+c.dir*west,y=st.d+c.dir*east
    const a=Math.min(x,y),z=Math.max(x,y)
    result.push({a,z,span:(z-a)/Math.round((z-a)/step)})
  }
  // The Yongin and airport guideways (554528010, 227558575) are elevated
  // throughout their running sections. Uijeongbu has its own cross-section.
  if(key==='Kk'||key==='Kp')result.push({a:0,z:c.length})
  // At the depot throat (OSM crossover 681836510 and yard 681836511)
  // Uijeongbu joins a common formation up to the covered stop 1026054242.
  if(key==='KjD'){
    const throat=project(c,10054,-18243)
    if(throat!==undefined)result.push(c.dir===1?{a:0,z:throat}:{a:throat,z:c.length})
  }
  // Suin–Bundang uses the Ansan Line between Hanyang University and Oido.
  const keys=key.startsWith('K1')?['K1','K1S']:key==='KfG'?['Kf','KfG']:key==='Kd'?['Kd','K4']:[key]
  for(const line of keys)for(const [x,z,u,v] of anchors[line]??[]){
    const p=project(c,x,z),q=project(c,u,v)
    if(p===undefined||q===undefined)continue
    const a=Math.min(p,q),b=Math.max(p,q)
    // The two Seongsu branch stops are nearly 200 m apart. Way 417356769
    // carries the arriving track beyond the start of 619733912.
    if(key==='K2S'){
      const st=c.stations.find(s=>s.stop.name==='성수')!
      result.push(c.dir===1?{a:st.d-st.half,z:b+2}:{a:a-2,z:st.d+st.half})
    }
    // The chosen departure can split a Line 2 bridge across the loop seam.
    else if(key==='K2'&&b-a>c.length/2)result.push({a:0,z:a+2},{a:b-2,z:c.length})
    else result.push({a:a-2,z:b+2})
  }
  // The viaduct runs on past the terminus at Geomdan Oryu, as photographed
  // from the south (Commons, Q20823454_GeomdanOryu_Station_Panorama.jpg).
  if(key==='Kb')for(const span of result){
    if(span.a<5)span.a=-600
    if(span.z>c.length-5)span.z=c.length+600
  }
  decks.set(c,result)
  return result
}

export function railFoot(c:Course,d:number,x:number,fallback:number,width=0,length=0){
  const land=vergeLand.get(c)
  if(!land?.ground)return fallback
  const p=c.frame(d),r=x*c.layoutSign(d)
  const u=p.x-p.dz*r,v=p.z+p.dx*r
  let floor=land.ground(u,v)
  // A column centre can land on the uphill side of a terrain triangle.
  // Match the unbanked box transform and bury all four corners as well.
  if(width){
    const n=Math.ceil(width/3)
    for(let i=0;i<=n;i++)for(const t of [-length/2,length/2]){
      const q=width*(i/n-.5)
      floor=Math.min(floor,land.ground(u-p.dz*q+p.dx*t,v+p.dx*q+p.dz*t))
    }
  }
  return floor-p.y-.8
}

// Level of the ground itself, for paving and the foot of a flight. railFoot
// lies .8 m deeper to bury the base of a column.
export const railStreet=(c:Course,d:number,x:number,fallback:number)=>railFoot(c,d,x,fallback-.8)+.8

// The last profile point used to stop 17 m below the rail even where the
// excavated terrain fell away further. Sample each toe on its own side.
export function bankFoot(b:Batch,axis:Axis,stretch?:Axis,depth=13){
  return (d:number,x:number,y:number)=>y!==-depth?y:Math.min(y,railFoot(b.course,d,axis(d)+x*(stretch?.(d)??1),y))
}

type Axis=(d:number)=>number

// Short grass and bare earth on the slope should stay matte even at the
// low viewing angle under a viaduct. A repeating tile is shared by all runs.
export function bankSurface(b:Batch){
  const key='rail-bank'
  if(!b.kit?.keep||b.kit.has(key))return key
  const size=512,texels=new Uint8Array(size*size*4),rng=random(3477)
  const octave=(cells:number)=>{
    const values=Float32Array.from({length:cells*cells},()=>rng()-.5)
    const at=(x:number,y:number)=>values[(y%cells)*cells+x%cells]
    return (col:number,row:number)=>{
      const u=col*cells/size,v=row*cells/size,x=Math.floor(u),y=Math.floor(v)
      const f=smoothstep(0,1,u-x),g=smoothstep(0,1,v-y)
      return (1-g)*((1-f)*at(x,y)+f*at(x+1,y))+g*((1-f)*at(x,y+1)+f*at(x+1,y+1))
    }
  }
  const broad=octave(7),clump=octave(23),fine=octave(91)
  for(let row=0;row<size;row++)for(let col=0;col<size;col++){
    const patch=broad(col,row)+.74*clump(col,row)+.5*fine(col,row)
    const light=patch*26+67*(rng()-.5),dry=17*smoothstep(.05,.7,patch)
    const i=4*(row*size+col)
    texels[i]=97+light+dry;texels[i+1]=112+light;texels[i+2]=76+light*.75;texels[i+3]=255
  }
  const map=b.kit.keep(new T.DataTexture(texels,size,size))
  map.wrapS=map.wrapT=T.RepeatWrapping
  map.colorSpace=T.SRGBColorSpace;map.needsUpdate=true
  map.generateMipmaps=true;map.minFilter=T.LinearMipMapLinearFilter;map.magFilter=T.LinearFilter
  return b.kit.set(key,new T.MeshStandardMaterial({map,roughness:1}))
}

const light=(d:number,x:number)=>.88+.09*Math.sin(d*.073+x*.24)+.06*Math.cos(d*.31-x)

// Preserve the gravel shoulder and its shrubs. Below them continue with
// grassed benches instead of stretching the last few metres of gravel into
// a vertical face where the DEM falls away (Sindundoyechon, Jeongok).
export function suburbanBank(b:Batch,a:number,z:number,side:number,outer:Axis){
  const c=b.course,mid=(a+z)/2
  const st=c.line.code==='Kc'&&side===c.dir?c.nearest(mid):undefined
  // OSM 405575390 / 405486067. Just east of Hannam the nearest rail
  // comes within 6 m of the cycle path. Retain the narrow shoulder and
  // let the grassy slope spread out again as the path turns away.
  const wall=st?.stop.code==='K113'&&(mid-st.d)*c.dir>0&&(mid-st.d)*c.dir<440
  if(!wall&&verge(b,a,z,side,outer))return true
  const spread=wall?(d:number)=>{
    const p=c.frame(d),r=outer(d)*c.layoutSign(d)
    const space=-oksuOffset(p.x-p.dz*r,p.z+p.dx*r)-4.05
    return Math.max(.004,Math.min(smoothstep(275,410,(d-st.d)*c.dir),(space-1.72)/11.68))
  }:undefined
  if(wall){
    const curb=(d:number)=>outer(d)+side*1.94
    const face:ProfilePoint[]=[[-.1,-.84],[-.1,.08],[.1,.08],[.1,-13,.64]]
    b.sweep('cement',a,z,face.map(([x,y,k])=>[x*side,y,k]),0xa19f96,2.5,2,curb,
      undefined,false,undefined,0,bankFoot(b,curb))
    // A surveyed screen stands in for the open railing.
    const screened=verge(b,a,z,side,outer,true)
    if(!screened)for(const h of [.55,1.13])b.sweep('steel',a,z,[[-.03,h],[.03,h],[.03,h+.055]],0x898983,2,2,curb)
    if(!screened)for(let d=Math.ceil(a/2.5)*2.5;d<z;d+=2.5)b.box('steel',d,curb(d),.62,.076,1.18,.076,0x727571)
  }
  const shift=spread?(d:number)=>outer(d)+side*1.72*(1-spread(d)):outer
  const shoulder:ProfilePoint[]=[[1.72,-.31,.55],[2.53,-.44],[3.06,-.48],[4.8,-1.64,.56],[5.9,-3.32,.52]]
  const mirror=(points:ProfilePoint[])=>side===1?points:points.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse()
  // On the Gyeongui-Jungang and Gyeongchun lines grass and scrub begin at
  // the edge of the path beside the ballast (60723, 60636, 60701).
  const green=/^K[cf]/.test(c.line.code)
  b.sweep('stone',a,z,mirror(green?shoulder.slice(0,3):shoulder),0x988b75,2.15,2.5,shift,undefined,false,spread)
  if(green)b.sweep(bankSurface(b),a,z,mirror([[3.06,-.48,.9],[4.8,-1.64,.96],[5.9,-3.32]]),0xffffff,23,2.5,shift,light,false,spread)
  const axis=(d:number)=>shift(d)+side*5.9*(spread?.(d)??1)
  const ends=railDecks(c).flatMap(p=>[p.a,p.z]).filter(d=>d>a-23&&d<z+23)
  const stretch=(d:number)=>{
    let f=1
    for(const end of ends)f=Math.min(f,smoothstep(0,23,Math.abs(end-d)))
    return (.005+.995*f)*(spread?.(d)??1)
  }
  const profile:ProfilePoint[]=[[0,-3.32],[3.2,-8.2],[6.5,-11.2],[7.5,-11.27],
    [15,-18.4],[16,-18.47],[23,-25],[25,-36,.64]]
  const points=profile.map(([x,y,k])=>[side*x,y,k] as ProfilePoint)
  b.sweep(bankSurface(b),a,z,side>0?points:points.reverse(),0xffffff,23,2.5,axis,light,false,stretch,0,bankFoot(b,axis,stretch,36))
  return wall
}

// Join the two separate 1.33 m deep slabs. Keep the outer edge under the
// existing parapet and retain a narrow vertical face in a portal cutting.
export function railBank(b:Batch,a:number,z:number,left:Axis,right:Axis){
  const c=b.course,mid=(a+z)*.5
  const centre=(d:number)=>(left(d)+right(d))*.5
  b.sweep('stone',a,z,[[-.5,-.56],[.5,-.56]],0x847e71,2,2.5,centre,undefined,false,d=>right(d)-left(d)+4.9)
  const retained=c.line.code==='K9'||c.surfaceLevel(mid)>=c.frame(mid).y-.8
  // Wrap the slope into a wing wall over the last 18 m before a bridge.
  // Also close the profile gradually where it enters a portal cutting.
  const ends=railDecks(c).flatMap(p=>[p.a,p.z]).filter(d=>d>a-18&&d<z+18)
  const taper=(d:number)=>{
    let f=smoothstep(.8,2.2,c.frame(d).y-c.surfaceLevel(d))
    for(const end of ends)f=Math.min(f,smoothstep(0,18,Math.abs(end-d)))
    return .01+.99*f
  }
  const hanyang=(c.line.code==='K4'||c.line.code==='Kd')&&c.nearest(mid).stop.name==='한대앞'
  for(const side of [-1,1]){
    const level=!retained&&grassEdgeAt(c,mid)?(d:number)=>grassEdge(c,d):undefined
    const axis=(d:number)=>(side<0?left:right)(d)+side*(2.5+(level?.(d)??0))
    if(level){
      b.sweep(bankSurface(b),a,z,side>0?[[-1,-.47],[0,-.5]]:[[0,-.5],[1,-.47]],0xffffff,23,2.5,axis,light,false,d=>.01+level(d))
      for(let i=Math.floor(a/.9);i*.9<z;i++){
        const rng=random(i*7919+side*431),d=(i+rng())*.9,w=level(d)
        if(d>=a&&d<z&&w>1&&rng()<.7)grassClump(b,d,axis(d)-side*w*(.05+.68*rng()),-.5,.14+rng()*.3,rng)
      }
    }
    // Same survey axis as hanyang-platform.ts (OSM footbridge 700446438).
    // The near traffic lane starts about 39 m from that axis. A full slope
    // fits on three approaches but the southbound Line 4 throat is wider.
    const stretch=hanyang&&side===c.dir?(d:number)=>{
      const p=c.frame(d),r=axis(d)*c.layoutSign(d)
      const edge=(p.x-p.dz*r+10994.8)*.787-(p.z+p.dx*r-28443.85)*.617
      return Math.min(taper(d),Math.max(.05,(36.6-edge)/12))
    }:taper
    const profile:ProfilePoint[]=[[0,-.49],[.41,-.57],[.92,-.64],[5.6,-4.58,.96],
      [6.53,-4.63,.94],[12,-10.4,.84],[13,-10.48,.86],[20,-17,.82],[23,-30,.62]]
    const points=profile.map(([x,y,k])=>[side*x,y,k] as ProfilePoint)
    b.sweep(retained?'cement':bankSurface(b),a,z,side>0?points:points.reverse(),retained?0xa6a39b:0xffffff,
      retained?2.42:23,2.5,axis,retained?undefined:light,false,stretch,0,bankFoot(b,axis,stretch,30))
    const land=vergeLand.get(c)
    if(retained||!land?.plantingClear||!b.kit?.has?.('Seoul foliage'))continue
    for(let i=Math.floor(a/.78);i*.78<z;i++){
      const rng=random(i*17431+side*983),d=(i+rng())*.78
      if(d<a||d>=z||stretch(d)<.7)continue
      const t=rng(),low=rng()<.4
      const x=axis(d)+side*(low?6.53+5.47*t:.92+4.68*t)*stretch(d),y=low?-4.63-5.77*t:-.64-3.94*t
      const p=b.coord(d,x,y)
      if(!land.plantingClear(p.x,p.z,1.9)||land.ground&&land.ground(p.x,p.z)>p.y)continue
      if(rng()+Math.sin(d*.23)*.22>.77)tree(b,p.x,p.y,p.z,1.05+rng()*1.16,rng,1.54+rng(),true)
      else grassClump(b,d,x,y,.18+rng()*.35,rng)
    }
  }
}

// Resolve each station on a route-wide grid, including neighbours whose
// suggested adjustment could put them in the adjacent streaming section.
export function railPierSite(c:Course,d:number,centre:Axis,nominal=[0]){
  const land=vergeLand.get(c)
  if(!land?.railPierClear)return {d,posts:nominal}
  const clear=(x:number,z:number)=>land.railPierClear!(x,z,1.56)&&
    (c.line.code!=='Kc'||x<3350||x>3900||z<2500||z>3110||oksuOffset(x,z)<-6)
  // The U-Line uses a tighter 23 m pitch. Two neighbours must never
  // exchange places or touch when they approach a crossing from both ends.
  const shifts=[0,-3,3,-6,6,-9,9]
  if(c.line.train.code!=='Kj')shifts.push(-12,12)
  for(const delta of shifts){
    const s=d+delta,p=c.frame(s),x=centre(s),sign=c.layoutSign(s)
    const available=(offset:number)=>{
      const at=(x+offset)*sign
      return clear(p.x-p.dz*at,p.z+p.dx*at)
    }
    if(nominal.every(available))return {d:s,posts:nominal}
    // A slightly eccentric head at the nominal station avoids bunching
    // several bents against the same edge of a diagonal crossing.
    for(const offset of [-1,1,-2,2,-3,3,-4,4,-5,5,-6,6])
      if(available(offset))return {d:s,posts:[offset]}
  }
  // On long medians (Nowon, Samga), moving along the line never leaves
  // the carriageway. Straddle it with a crosshead and roadside columns.
  for(const delta of shifts){
    const s=d+delta,p=c.frame(s),x=centre(s),sign=c.layoutSign(s)
    const posts=[]
    for(const side of [-1,1])for(let r=7;r<=34;r++){
      const at=(x+side*r)*sign
      if(!clear(p.x-p.dz*at,p.z+p.dx*at))continue
      posts.push(side*r)
      break
    }
    if(posts.length===2&&posts[1]-posts[0]<=50)return {d:s,posts}
  }
}

export function railAbutment(b:Batch,d:number,x:number,w:number,gravel=false){
  const foot=Math.min(-1.6,railFoot(b.course,d,x,-12,w,1.1))
  b.box('cement',d,x,(foot-.52)*.5,w,-.52-foot,1.1,0xa6a399)
  if(gravel)for(const side of [-1,1]){
    const wing=x+side*(w/2+1.55)
    const bottom=Math.min(-3.5,railFoot(b.course,d,wing,-12,3.24,1))
    b.box('cement',d,wing,(bottom-.7)*.5,3.24,-.7-bottom,1,0x998f80)
  }
}

// A road-spanning portal can be five times as wide as a single pier.
// Deepen its crosshead only where the modelled grade leaves room below.
export function railCrosshead(b:Batch,d:number,x:number,top:number,w:number,h:number,l:number,paint:number){
  if(w>20){
    const room=top-(railFoot(b.course,d,x,-12)+.8)-4.8
    const depth=Math.max(h,Math.min(2.4,w*.052,room))
    l+=(depth-h)*.6
    h=depth
    b.box('cement',d,x,top-.1,w+.16,.17,l+.22,0xafaea9)
  }
  b.box('cement',d,x,top-h/2,w,h,l,paint)
  return top-h
}

export function railViaduct(b:Batch,a:number,z:number,left:Axis,right:Axis,gravel=false,platform?:Platform){
  const c=b.course
  const centre=(d:number)=>(left(d)+right(d))*.5
  const dangsan=c.line.code==='K2'&&platform?.stop.code==='237'
  const shed=platform&&!!elevated(c,platform)
  const suspended=platform&&(dangsan||shed||konkuk(c,platform))
  const width=(d:number)=>right(d)-left(d)+(platform?10.48:5.48)
  // At Konkuk, Dangsan and the 1980s sheds the station supplies the side slabs with stair openings.
  const slab=suspended?(d:number)=>right(d)-left(d)+2*platform.edge:width
  // The crossheads meet its floor in the middle and the platform slab
  // at either end. Keep the same pier grid across the platform limits.
  const hall=dangsan?84:shed?lineTwoHall:suspended?hallHalf:platform?.stop.name==='성수'?69:0
  const full=(from:number,to:number)=>b.sweep('cement',from,to,[[-.5,-1.56],[-.5,-1.18],[.5,-1.18],[.5,-1.56],[-.5,-1.56]],
    0xb7b6af,2,2.5,centre,undefined,false,slab)
  // Steps down to a ticket hall pass through the slab as well.
  const holes=platform&&!suspended?stairHoles(c,platform,right(platform.d)-left(platform.d)):[]
  if(holes.length){
    const lo=Math.min(z,Math.max(a,platform!.d-7)),hi=Math.max(a,Math.min(z,platform!.d+7)),half=slab(platform!.d)/2
    full(a,lo);full(hi,z)
    let from=-half
    for(const [l,r] of [...holes,[half,half]]){
      if(l>from+.01)b.sweep('cement',lo,hi,[[from,-1.56],[from,-1.18],[l,-1.18],[l,-1.56],[from,-1.56]],0xb7b6af,2,2.5,centre)
      from=r
    }
  }else full(a,z)
  // Swept slabs cast no shadow. Blocks hidden inside it darken the ground below,
  // which otherwise shows the sleepers alone as stripes.
  if(!platform){
    const n=Math.ceil((z-a)/6),l=(z-a)/n
    for(let i=0;i<n;i++){
      const d=a+(i+.5)*l
      b.box('cement',d,centre(d),-1.37,width(d)-.2,.3,l+.02,0xb7b6af)
    }
  }
  if(shed)shedGirders(b,a,z,platform,left,right)
  else if(!platform)eastGirders(b,a,z,left,right)
  const deck=railDecks(c).find(p=>(a+z)*.5>=p.a&&(a+z)*.5<p.z)
  for(const d of [a,z]){
    if(d===a?deck?.a!==d:deck?.z!==d)continue
    if(d<=0||d>=c.length)continue
    railAbutment(b,d,centre(d),width(d)+.26,gravel)
  }
  const length=deck?deck.z-deck.a:0
  // A short road underpass rests on its two abutments. Keep the entire
  // opening clear, including on adjacent sections of a longer bridge.
  if(length&&length<18)return
  const pitch=length?length/Math.max(1,Math.round(length/27)):27
  const origin=deck?deck.a+pitch/2:0
  for(let i=Math.ceil((a-12-origin)/pitch);origin+i*pitch<z+12;i++){
    const at=origin+i*pitch
    if(deck&&(at<deck.a||at>=deck.z))continue
    const site=railPierSite(c,at,centre)
    if(!site||site.d<a||site.d>=z||deck&&(site.d<deck.a+2||site.d>=deck.z-2)||underTruss(c,site.d))continue
    const {d,posts}=site,x=centre(d),half=width(d)*.5-.18
    // A crosshead beside the steps stops short of their openings.
    const room=holes.length&&Math.abs(d-platform!.d)<(hall?8.2:11)?holes[1][0]-.1:Infinity
    const lo=Math.max(-room,Math.min(-half,posts[0]-1.7)),hi=Math.min(room,Math.max(half,posts[posts.length-1]+1.7))
    const underHall=platform&&hall&&Math.abs(d-platform.d)<hall
    const ceiling=underHall?(suspended&&!shed?hallBase:-4.90):-1.53
    const soffit=railCrosshead(b,d,x+(lo+hi)*.5,ceiling,hi-lo,.92,2.2,0xbdb9b2)
    const top=soffit+.05
    for(const at of posts){
      const bottom=Math.min(top-.52,railFoot(c,d,x+at,-16,2.32,1.92))
      b.box('cement',d,x+at,soffit-.09,at===0?5.4:3.4,.38,2.05,0xb5b3a8)
      if(shed){
        b.pole('column',d,x+at,(bottom+top)*.5,1.06,top-bottom,0xb7b3a9)
        hazardBand(b,d,x+at)
      }else b.box('column',d,x+at,(bottom+top)*.5,2.32,top-bottom,1.92,0xa6a399)
      if(platform?.stop.name==='성수')seongsuBands(b,d,x+at)
    }
  }
}
