// Hanging direction boards on the Korail platforms of Line 1, read from
// photographs of 2021–2024. See docs/seoul-line1-surface-stations.md.
// up = towards Yeoncheon, down = towards Incheon, Sinchang and Seodongtan.
export type BoardLook={
  ground:'blue'|'light'|'navy'|'black'
  /** outlined box, or large bare figure */
  figure:'box'|'big'
  /** Line 1 roundel, and whether the names are parted by dots */
  roundel?:boolean,dots?:boolean
  /** one long board for both tracks of an island */
  joined?:boolean
}
export type Board={names:readonly string[],number?:string}
type Row={look?:BoardLook,downLook?:BoardLook,up?:readonly string[],down?:readonly string[],
  /** other face of an island whose two tracks run the same way */
  far?:'pass'|'express'|'same'|readonly string[]}
const box:BoardLook={ground:'blue',figure:'box'},dots:BoardLook={...box,dots:true}
const big:BoardLook={ground:'blue',figure:'big'},navy:BoardLook={ground:'navy',figure:'big',roundel:true}
const north=['의정부','서울','인천'],city=['구로','서울','연천'],south=['서울역','청량리','광운대']
const gyeongin=(far:Row['far'],look=dots,up:readonly string[]=city):Row=>({look,up,far})
const rows:Record<string,Row>={
  '100-3':{look:navy,down:north},'100-2':{look:navy,down:north},'100-1':{look:navy,down:['인천','서울','의정부']},
  '100':{look:navy,down:['동두천','청량리','인천']},
  '101':{down:north,far:'same'},'102':{down:north},'103':{down:north,far:'same'},'104':{down:north,far:'same'},'105':{down:north,far:'same'},'106':{down:north},'107':{far:'same'},'108':{down:north},'109':{down:north},
  '110':{look:navy,down:['회룡','인천']},'111':{look:navy,down:['망월사','인천','구로']},'112':{look:{ground:'navy',figure:'big'},down:['인천','서울역']},
  '114':{down:['방학','구로','인천']},'116':{look:navy,down:['서동탄','구로','인천','녹천']},
  '119':{look:dots,down:['석계','구로','병점','서동탄']},'121':{look:{ground:'navy',figure:'box'},down:['구로','인천','서동탄']},
  '122':{look:{...big,roundel:true},down:['서동탄','인천','구로']},
  '123':{look:dots,up:['외대앞','광운대','의정부','소요산'],down:['청량리','인천','서동탄']},
  '134':{look:big,up:['의정부','서울역','연천','동두천'],down:['부천','인천','천안','신창']},
  '136':{look:{...big,roundel:true},down:['인천','신창']},'139':{look:big,down:['인천','천안','신창']},
  '140':{look:navy,down:['신창','천안','병점','인천']},'141':{look:dots,up:['서울역','청량리','소요산']},
  '142':{look:navy,up:['연천','서울역','구로']},
  '143':gyeongin('express'),'144':gyeongin('pass'),'146':gyeongin('express',box),'147':gyeongin('pass',{...big,roundel:true},['구로','서울역','연천']),
  '148':gyeongin('express'),'149':gyeongin('pass'),'150':gyeongin('express',box),'151':gyeongin('pass'),'152':gyeongin('express'),'153':gyeongin('pass'),
  '154':gyeongin('express'),'155':gyeongin('pass',{ground:'navy',figure:'big'},['연천','서울역','구로']),'156':{...gyeongin('express'),down:['제물포','인천'],downLook:{ground:'navy',figure:'big',joined:true}},
  '157':gyeongin('pass'),'158':gyeongin('express',box),'159':gyeongin('pass',box),'160':gyeongin('express'),
  '161':{look:navy,up:['연천','구로']},
  P142:{up:['서울역','청량리']},P143:{look:{...dots,ground:'light'},up:['가산디지털단지','서울역','광운대']},P144:{look:dots,up:['구로','서울역','청량리']},
  P145:{look:dots,up:['금천구청',...south]},P146:{look:dots,up:['석수',...south]},P147:{look:big,down:['병점','천안','신창']},
  P148:{look:dots,up:['광운대','청량리','서울역','안양']},P149:{look:big,up:['구로','광운대','청량리']},P150:{look:dots,up:south},
  P151:{look:dots,up:['군포',...south]},P152:{look:big,up:['구로','서울','광운대','청량리'],far:['서울 급행']},
  P153:{look:big,up:['서울','광운대','청량리']},P157:{look:{...dots,roundel:true},down:['평택','천안','신창']},
  'P157-1':{look:dots,up:['병점','천안','청량리']},P159:{look:dots,up:['수원','구로','서울역','청량리']},
  P161:{look:dots,up:['수원','구로','서울역','청량리']},P163:{up:['송탄','오산','수원','서울']},
  P167:{look:{...big,roundel:true},up:['청량리','서울','구로','수원']},P168:{look:{ground:'black',figure:'big',roundel:true},up:['구로','서울','청량리']},
  P173:{look:{ground:'navy',figure:'box'},up:['청량리','천안','아산']}
}
// Stations with a blue name board standing on the roof of the hall.
export const roofNames=new Set(['160','100','101','103','104','105','106','107','108','109','112','114','115','110','118','121','122','123','143','144','145','146','149','151','153','154','155','156','152','157','158','159',
  'P144','P146','P153','P154','P159','P160','P152','P157','P161','P162','P164','P166','P167','P168','P158','P171','P173','P174'])
// Blue upright name beside the approach: Wolgye (#20242), Uijeongbu (#36074),
// Dangjeong (#18867), Osan Univ. (#18868), Seonghwan (#19098), Bongmyeong (#37390).
export const nameBlades=new Set(['118','110','P151','P159','P166','P170'])
const english:Record<string,string>={
  의정부:'Uijeongbu',서울:'Seoul',서울역:'Seoul Station',인천:'Incheon',동두천:'Dongducheon',청량리:'Cheongnyangni',소요산:'Soyosan',연천:'Yeoncheon',
  회룡:'Hoeryong',망월사:'Mangwolsa',구로:'Guro',방학:'Banghak',서동탄:'Seodongtan',녹천:'Nokcheon',석계:'Seokgye',병점:'Byeongjeom',외대앞:'Hankuk Univ. of Foreign Studies',
  광운대:'Kwangwoon Univ.',부천:'Bucheon',제물포:'Jemulpo',천안:'Cheonan',신창:'Sinchang',부평:'Bupyeong',주안:'Juan',동인천:'Dongincheon',가산디지털단지:'Gasan Digital Complex',
  금천구청:'Geumcheon-gu Office',석수:'Seoksu',안양:'Anyang',군포:'Gunpo',평택:'Pyeongtaek',수원:'Suwon',송탄:'Songtan',오산:'Osan',아산:'Asan',
  '서울 급행':'Seoul Rapid','용산 급행':'Yongsan Rapid','동인천 급행':'Dongincheon Rapid','동인천(특급·급행)':'Dongincheon (Express · Rapid)','급행열차 통과선':'Non-Boarding Track(Express Train)'
}
export const boardEnglish=(name:string)=>english[name]??''
// Boards which were not photographed name the hubs still ahead.
function ahead(code:string,down:boolean):readonly string[]{
  const [main,sub]=code.replace('P','').split('-'),n=+main-(sub&&code[0]!=='P'?+sub/10:0),rail=code[0]==='P'
  const pick=(list:[number,string][],size=3)=>list.filter(([at])=>down?at>n:at<n).slice(0,size).map(([,name])=>name)
  if(rail)return down?pick([[157,'병점'],[169,'천안'],[177,'신창']]):n>156?pick([[155,'수원'],[141,'구로'],[133,'서울역'],[124,'청량리']],4):south
  if(n<124)return down?pick([[110,'의정부'],[141,'구로'],[161,'인천']]):pick([[110,'의정부'],[101,'동두천'],[100,'소요산'],[99.7,'연천']]).slice(-2)
  if(n<142)return down?['인천','천안','신창']:['서울역','청량리','연천']
  return down?pick([[152,'부평'],[156,'주안'],[161,'인천']]):city
}
/** Boards over the near edge for trains running `dir`, over the other edge of
 *  an island, and over a parallel track of the same direction. */
export function line1Boards(code:string,dir:number,number?:string):{look:BoardLook,near:Board,opposite?:Board,far?:Board}|undefined{
  if(!/^(1\d\d|P\d+)(-\d)?$/.test(code)||+code>=124&&+code<=133)return
  const row=rows[code]??{},down=dir>0,look=(down?row.downLook:undefined)??row.look??box
  const side=(down:boolean):readonly string[]=>(down?row.down:row.up)??ahead(code,down)
  // At a terminus every track is signed for the way back.
  const other=side(!down),own=side(down),near:Board={names:own.length?own:other,number}
  const next=number==='3'?'4':number==='2'?'1':undefined
  const far:Board|undefined=row.far==='pass'?{names:['급행열차 통과선'],number:down?'3':'2'}:
    row.far==='express'?{names:down?[code==='156'?'동인천(특급·급행)':'동인천 급행']:code==='146'?['구로','용산 급행']:['용산 급행'],number:down?'3':'2'}:
    row.far==='same'?{names:near.names,number:next}:row.far&&!down?{names:row.far}:undefined
  return {look,near,opposite:other.length?{names:other}:undefined,far}
}
