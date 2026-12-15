/**
 * Metres. Pitch is the nominal space per car, width the bodyshell (excluding
 * marker lights), height the roof (excluding HVAC housings and pantographs).
 * See scripts/train/README.md for rolling stock references and approximations.
 */
import {lineFiveCar} from './line5.ts'
import {stock} from '../seoul/stock.ts'
export interface TrainSpec {
  code:string
  series:string
  count:number
  length:number
  width:number
  height:number
  floor:number
  gauge:number
  wire:number
  doors:number[]
  doorWidth:number
  /** Enamel, waist band, secondary stripe, seats, backrest, deck, grab handles. */
  body:number
  band:number
  accent:number
  seat:number
  back:number
  deck:number
  grip:number
  number:string
}

const fleet:Record<string,TrainSpec>={}
const silver=0xc8d0d4
function car(code:string, series:string, number:string, count:number, length:number, width:number,height:number,floor:number,gauge:number,
             doorCount:number,doorWidth:number,body:number,band:number,accent:number,seat:number,back:number,deck:number,grip:number){
  // The same door stations are used on every car, including the two end cars.
  const pitch=code==='Ka'?4.22:code==='Kj'?3.95:code==='Kk'?8.64:code==='E'?5.11:code==='S'?4.82:doorCount===4?4.72:length===18?6:5.18
  const doors=Array.from({length:doorCount},(_,i)=>(i-(doorCount-1)/2)*pitch)
  const wire=/^K[bj-np]/.test(code)||code==='M'||code==='G'?0:code==='E'?3.60:4.60
  fleet[code]={code,series,number,count,length,width,height,floor,gauge,wire,doors,doorWidth,body,band,accent,seat,back,deck,grip}
}

car('G','1000','1025',6,16,2.598,3.465,1.06,1.435,3,1.30,0xffbf17,0xb12828,0xfcf8e9,0xd99334,0xe5a341,0xd9bd97,0xf1ebe1)
car('M','2000','2026',6,18,2.78,3.48,1.065,1.435,3,1.40,0xe00d27,0xf3f3ed,0x61212a,0x343338,0xd72146,0xb16a74,0x282326)
car('H','13000','13111',7,20,2.78,3.585,1.14,1.067,4,1.30,silver,0xbccbd4,0x7b9aab,0x4c596e,0x617284,0x38476b,0xf0edeb)
car('T','15000','15001',10,20,2.80,3.635,1.14,1.067,4,1.80,silver,0x079edc,0x143c76,0x21448d,0x294fa5,0x827f76,0xece7db)
car('C','16000','16030',10,20,2.80,3.635,1.14,1.067,4,1.30,silver,0x00a582,0xb7df64,0x204886,0x254e96,0x465477,0xe1e3e3)
car('Y','17000','17105',10,20,2.80,3.585,1.14,1.067,4,1.30,silver,0xc95c2d,0xedd02d,0x35313a,0xffce12,0x4f5053,0x9d3b23)
car('F','17000','17188',8,20,2.80,3.585,1.14,1.067,4,1.30,silver,0xc95c2d,0xedd02d,0x35313a,0xffce12,0x4f5053,0x9d3b23)
car('Z','18000','18007',10,20,2.78,3.585,1.14,1.067,4,1.30,silver,0xb9a8e0,0x6d499b,0x623b87,0x92469a,0x67598b,0x5f4099)
car('N','9000','9803',8,20,2.78,3.635,1.14,1.067,4,1.30,silver,0x00acb2,0x008e7a,0x2d8987,0x389986,0x77847e,0xf2eee9)
car('A','5500','5503-8',8,18,2.76,3.62,1.13,1.435,3,1.30,0xf2efe5,0xe64a43,0xcfaa6a,0x9a3549,0xb13f53,0x757374,0xedece9)
car('I','6500','6510-8',8,20,2.78,3.63,1.13,1.067,4,1.30,silver,0x0068e8,0x124ea7,0x2858a0,0x3664aa,0x676d77,0xededeb)
car('S','10-300','10-450',10,20,2.77,3.64,1.13,1.372,4,1.30,silver,0x7ebc31,0x285d93,0x467e77,0x519171,0x777c77,0xe9e8dd)
car('E','12-600','12-691',8,16.5,2.49,3.138,.80,1.435,3,1.30,silver,0xb82c61,0xd87192,0x972b53,0xb63968,0x444b60,0xefede2)

// Car pitch, shell width and roof excluding rooftop air conditioners.
// U Line uses the 26.14 m two-car pitch from the system description.
// The shell and projecting coupler do not occupy the full pitch.
const lightRail:Record<string,[number,number,number,number]>={
  // Incheon 2. A two-car 34.4 m train with 1.30 m outside sliding doors.
  // https://www.ictr.or.kr/main/railway/major_facility/electric2.jsp
  Kb:[17.2,2.65,3.6,3],
  Kj:[13.07,2.076,3.483,3],
  Kk:[16.13,3.2,3.602,2],
  Kn:[9.64,2.4,3.5,2]
}
const leadNumbers:Record<string,string>={
  K1:'312025',K2:'2017',K3:'3016',K4:'4058',K5:lineFiveCar('5101',0),K6:'6017',K7:'7062',K8:'8017',K9:'9017',
  Ka:'1017',Kb:'2017',Kc:'321017',Kd:'351017',Kf:'361004',Kg:'D017',Kh:'371012',Ki:'391017',
  Kj:'A10',Kk:'105',Kl:'UL114',Km:'1117',Kn:'SL308',Ko:'A017',Kp:'1001A'
}
for(const [code,[series,count,,body,band,accent,seat]] of Object.entries(stock)){
  const small=/^K[bj-np]/.test(code)
  const [length,width,height,doors]=lightRail[code]??(small?[13.6,2.65,3.51,2]:code==='Ka'?[18,2.8,3.75,4]:[20,3.12,3.75,4])
  car(code,series,leadNumbers[code]??series.slice(0,-2)+'17',count,length,width,height,
    small?.98:1.15,1.435,doors,1.3,body,band,accent,seat,seat,0x858c93,0xececea)
}

// Approximate centre spacing from the equipment bays in the side views.
// https://2427junction.com/koreaincheon02.html
fleet.Kb.doors=[-4.65,0,4.65]

// GTX-A has three 1.3 m single-leaf plug doors per side. Approximate the
// centre spacing from Hyundai Rotem's side elevation. Keep the 20 m pitch
// between car centres (19.57 m body plus the inter-car gap in this model).
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/6-3.jpg
fleet.Ko.doors=[-6.2,0,6.2]
fleet.Ko.height=3.7

// AREX local set 223, airport end first. Car numbers skip positions 5 and 6.
export const airportCars=['2823','2723','2423','2323','2223','2123'] as const
type StationName={name:string}
export function airportLead(route:readonly StationName[],calls:readonly StationName[]|undefined,destination:string){
  const from=route.findIndex(s=>s.name===calls?.[0]?.name)
  const to=route.findIndex(s=>s.name===(calls?.at(-1)?.name||destination))
  return destination==='서울역'||to>=0&&from>to?airportCars[5]:airportCars[0]
}
export function airportCar(lead:string,index:number){
  return airportCars[lead===airportCars[5]?5-index:index]
}
fleet.Ke.number=airportCars[0]
car('KeX','1000','1101',6,20,3.12,3.75,1.15,1.435,2,1.3,0xe6eef2,0xe98231,0x305380,0x305380,0x426aa0,0x818a99,0xcccccc)
fleet.KeX.doors=[-6.72,6.72]

export const lineOneCars=['312025','311047','5111','312014'] as const
/** Six-digit KORAIL cab cars use 0 and 9 for the car position. The
 * 5000-series set still carries the older 51xx / 50xx pair of numbers. */
export function lineOneTail(lead:string) {
  return lead==='5111'?'5011':lead.slice(0,3)+'9'+lead.slice(4)
}
// Former SMRT sets run from the 0 end through the highest position to 1.
// Seoul Metropolitan Rapid Transit, 직원이 알아야 할 Q&A (2016), 차량번호.
// Line 8 omits positions 3 and 5.
const positions:Record<string,readonly number[]>={
  K6:[0,7,6,5,4,3,2,1],K7:[0,7,6,5,4,3,2,1],K8:[0,7,6,4,2,1]
}
// Exterior numbers on the outer loop (Gangbyeon) and on the two branches.
// https://www.youtube.com/watch?v=Vn5fVbuJe6c&t=50s
// https://www.youtube.com/watch?v=JtqHlg_QkOE&t=35s
// https://www.youtube.com/watch?v=N1ENLCuaky0&t=8s
export function lineTwoReverse(code:string,calls:readonly {code:string}[],destination:string){
  const a=calls[0]?.code,b=calls[1]?.code
  if(code==='K2'){
    const step=Number(b)-Number(a)
    return step===-1||step===42
  }
  if(a&&b){
    const origin=code==='K2D'?'234':'211'
    const order=(s:string)=>s===origin?0:s.startsWith(origin+'-')?Number(s.slice(4)):NaN
    const step=order(b)-order(a)
    if(step)return step<0
  }
  return destination===(code==='K2D'?'신도림':'성수')
}
export function metroCar({code,number}:TrainSpec,index:number){
  if(code==='K5')return lineFiveCar(number,index)
  const position=positions[code]?.[index]
  return position===undefined?undefined:number[0]+position+number.slice(2)
}
export function rearNumber(spec:TrainSpec){
  const {code,number,count}=spec
  if(code==='K1')return lineOneTail(number)
  const metro=metroCar(spec,count-1)
  if(metro)return metro
  if(code==='Ke')return airportCar(number,count-1)
  if(code==='KeX')return '1801'
  if(code==='K2')return '2'+(number[1]==='0'?count-1:0)+number.slice(2)
  if(/^K[cdfhi]$/.test(code))return number.slice(0,3)+'9'+number.slice(4)
  if(code==='Kj')return 'B10'
  if(code==='Kl')return 'UL214'
  if(code==='Km')return '1217'
  // SL108 + SL208 + SL308, Saetgang https://transphoto.org/articles/9190/?lang=de
  if(code==='Kn')return 'SL108'
  if(code==='Kp')return '1001B'
  if(/^K[abg]$/.test(code))return number[0]+'1'+number.slice(2)
  if(/^K[349o]$/.test(code))return number[0]+(count-1)+number.slice(2)
  return number
}
export function getTrainSpec(code:string,vehicle?:string):TrainSpec {
  const spec=fleet[code]??fleet[code.startsWith('K')?code.slice(0,2):code==='Mb'?'M':code]
  if(!spec) throw new RangeError('Unknown metro line '+code)
  const count=code==='K1G'||code==='K2S'?4:code==='K2D'?6:spec.count
  const result={...spec,count,doors:spec.doors.slice()}
  if(code==='K2S')result.number='2058'
  if(code==='K2D'){result.number='2045';result.body=0xeeeeef}
  if(spec.code==='K5'&&vehicle==='5001')result.number='5001'
  if(spec.code==='K1'){
    result.number=lineOneCars.find(n=>n===vehicle)??'312025'
    result.series=result.number==='5111'?'5000':result.number.slice(0,3)+'000'
    result.body=result.number==='312025'?0xe7e6e2:result.number==='312014'?0xa4a4a2:0xb3b4ae
  }
  return result
}
