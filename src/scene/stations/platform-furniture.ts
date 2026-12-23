import {HALF,PI,type Batch} from '../geometry.ts'

// Machines on the open platforms: Dongam (#20331, #20334), Dongincheon
// (#35744), Jung-dong (#35846), Bugae (#35817) and Gunpo (#18857).
export const vendingStops=new Set(['P150','149','151','154','160'])
// Green litter baskets beside the posts: Yeokgok (#29194), Jung-dong
// (#35846), Bugae (#4329), Anyang (#29739), Gunpo (#29879), Dangjeong (#5961), Geumcheon-gu Office (#279),
// Sungkyunkwan Univ. (#283), Songtan (#29654) and Seojeong-ri (#29652). The one of
// Jiksan (#5971) is a white frame with a clear bag.
export const basketStops=new Set(['146','P144','P153','P162','149','151','P147','P150','P151','P163','P167'])
/** Snack and drink machines side by side along the platform, facing side s.
 *  The snack machine is black at Dongam (#20331), pale grey at Dongincheon. */
export function vendingPair(b:Batch,d:number,x:number,s:number,f:number,pale=false){
  const front=x+s*.4
  b.box('paint',d-.58,x,f+.96,.8,1.84,1.12,pale?0xb4b9bc:0x33363a)
  b.box('paint',d+.55,x,f+.96,.8,1.84,1.08,0xd9dad8)
  for(const o of [-.58,.55])b.box('rubber',d+o,x,f+.03,.76,.06,1.06,0x24272a)
  // Snack machine: dark glass over four shelves, with a narrow keypad.
  b.box('rubber',d-.7,front,f+1.13,.03,1.36,.8,0x16191c)
  for(let j=0;j<4;j++){
    b.box('steel',d-.7,front+s*.02,f+.56+j*.32,.03,.025,.78,0x9a9da0)
    for(let i=0;i<5;i++)b.box('paint',d-1.02+i*.16,front+s*.02,f+.66+j*.32,.03,.17,.11,[0xb4502e,0xd2a53c,0x3f6f9e,0x5c8a4d,0x9b9186][(i+j*2)%5])
  }
  b.box('steel',d-.14,front+s*.01,f+1.2,.03,.5,.16,0x8f9396)
  b.box('light',d-.14,front+s*.03,f+1.36,.012,.09,.11,0x90d486)
  // Drink machine: a lit case of cans above a plain front.
  b.box('light',d+.55,front,f+1.42,.03,.82,.98,0xcfd8e2)
  for(let j=0;j<3;j++){
    b.box('paint',d+.55,front+s*.02,f+1.04+j*.26,.035,.045,.98,0x3f86b4)
    for(let i=0;i<8;i++)b.pole('light',d+.16+i*.111,front+s*.022,f+1.14+j*.26,.031,.14,[0x3f8f4a,0xb23a2a,0x3a5f96,0xe0b250,0x7d5136,0xc6d2e2][(i*2+j)%6])
  }
  b.box('steel',d+.8,front+s*.01,f+.82,.025,.26,.34,0x595d61)
  for(const o of [-.58,.55])b.box('rubber',d+o,front+s*.005,f+.3,.025,.2,.78,0x202326)
  b.face('shadow',d,x,f+.03,1.6,3.2,0,0xffffff,-HALF)
}
/** Plastic drum with a clear liner over the rim. */
export function litterBasket(b:Batch,d:number,x:number,f:number,clear=false){
  if(clear){
    b.pole('glass',d,x,f+.38,.24,.7,0xeef2f2)
    for(const y of [.05,.74])b.pole('paint',d,x,f+y,.27,.05,0xe6e8e7)
    for(const [p,q] of [[-.24,0],[.24,0],[0,-.24],[0,.24]])b.box('paint',d+p,x+q,f+.4,.03,.7,.03,0xe6e8e7)
    return
  }
  b.pole('paint',d,x,f+.31,.25,.6,0x5a9d52)
  b.pole('glass',d,x,f+.66,.27,.12,0xe4ece6)
  b.box('paint',d,x+.24,f+.42,.02,.17,.24,0xe9ebe8)
  b.box('paint',d,x-.24,f+.42,.02,.17,.24,0xe9ebe8)
}

/** Seats against the rear wall, with the distance of their middle from the edge:
 *  Deokgye (#24516), in front of the deep sill, and Nokcheon (#29600). */
export const wallSeats:Record<string,number>={'106':.84,'117':.46}
// Emergency telephones on the posts: Nokcheon (#29600), Sosa (#274),
// Pyeongtaek Jije (#285) and Seodongtan (#25522).
export const phoneStops=new Set(['117','147','P164','P157-1'])
/** Telephone on a post at x, with its red plate standing out towards side s. */
export function postPhone(b:Batch,d:number,x:number,s:number,f:number){
  const q=x+s*.4
  b.box('paint',d,x+s*.24,f+1.42,.16,.42,.26,0xd9dcdb)
  b.box('rubber',d,x+s*.33,f+1.44,.04,.24,.08,0x2a2d30)
  b.box('paint',d,q,f+2.52,.36,.36,.03,0xb52534)
  b.face('phone-plate',d+.024,q,f+2.52,.35,.35,PI)
  b.face('phone-plate',d-.024,q,f+2.52,.35,.35,0)
}

type Shop={fascia:number;frame:number;panel:number;open?:boolean}
/** Convenience shops on the islands, without their lettering: Deokjeong
 *  (#266) with shutters down, Seokgye (#26743), Yeokgok (#503) with glass
 *  walls and shelves, and Songnae (#19354). */
export const shopStops:Record<string,Shop>={
  '105':{fascia:0xb02c30,frame:0xa22a2e,panel:0xc3c8ca},
  '120':{fascia:0x8f999d,frame:0x9ea7a9,panel:0xe2e6e5},
  '146':{fascia:0xe07a35,frame:0xb9bfc1,panel:0xd8dcdb,open:true},
  '150':{fascia:0xdb6a34,frame:0x2f7d52,panel:0xd9824d,open:true}
}
export function platformShop(b:Batch,d:number,x:number,f:number,shop:Shop){
  const long=3.4,wide=2,high=2.36
  b.box('paint',d,x,f+.07,wide,.14,long,0x5b5f61)
  b.box('paint',d,x,f+high,wide+.12,.42,long+.12,shop.fascia)
  b.box('light',d,x,f+high-.225,wide-.1,.02,long-.1,0xe8eef2)
  for(const p of [-1,1])for(const q of [-1,1])b.box('paint',d+p*(long/2-.05),x+q*(wide/2-.05),f+1.1,.1,2.1,.1,shop.frame)
  for(const s of [-1,1]){
    const u=x+s*(wide/2-.04)
    for(const o of [-.57,.57])b.box('paint',d+o,u,f+1.1,.07,2.1,.06,shop.frame)
    b.box('paint',d,u,f+.34,.06,.42,long-.2,shop.open?shop.panel:shop.frame)
    if(shop.open)b.box('glass',d,u,f+1.34,.03,1.6,long-.2,0xdbe6e6)
    else b.box('front-panel',d,u,f+1.34,.03,1.6,long-.2,shop.panel)
    const e=d+s*(long/2-.04)
    b.box('paint',e,x,f+.34,wide-.2,.42,.06,shop.open?shop.panel:shop.frame)
    if(shop.open)b.box('glass',e,x,f+1.34,wide-.2,1.6,.03,0xdbe6e6)
    else b.box('front-panel',e,x,f+1.34,wide-.2,1.6,.03,shop.panel)
  }
  if(shop.open)for(let j=0;j<4;j++){
    const y=f+.5+j*.42
    b.box('paint',d,x,y,.5,.04,long-.7,0xd6d6d2)
    for(let i=0;i<9;i++)b.box('paint',d-1.2+i*.3,x,y+.13,.44,.22,.2,[0xc9543a,0xe0b04a,0x4b79a8,0x67945a,0xe5ddcc,0x8b5a78][(i*3+j)%6])
  }
  b.face('shadow',d,x,f+.03,3,4.6,0,0xffffff,-HALF)
}

/** Waiting room on the island of Jiksan (#5971, #5970): glass walls, a deep
 *  grey-blue ribbed fascia and a louvred panel at one corner. The footprint is
 *  an estimate. */
export const roomStops=new Set(['P167'])
export function islandRoom(b:Batch,d:number,x:number,f:number){
  const w=2.5,l=4.8,h=2.3,frame=0x8f98a3
  for(const s of [-1,1]){
    b.box('glass',d,x+s*w/2,f+h/2,.03,h,l,0x9fb4bb)
    b.box('glass',d+s*l/2,x,f+h/2,w,h,.03,0x9fb4bb)
    b.box('steel',d,x+s*w/2,f+.06,.08,.12,l,frame)
    b.box('steel',d+s*l/2,x,f+.06,w,.12,.08,frame)
    for(let i=0;i<=4;i++)b.box('steel',d+(i/4-.5)*l,x+s*w/2,f+h/2,.07,h,.06,frame)
    for(const o of [-.5,0,.5])b.box('steel',d+s*l/2,x+o*w,f+h/2,.06,h,.07,frame)
    // Louvred cabinet by the door.
    b.box('paint',d+s*(l/2+.03),x+s*w*.32,f+1.1,.62,2.1,.08,0x7f8893)
    for(let i=0;i<9;i++)b.box('rubber',d+s*(l/2+.075),x+s*w*.32,f+.45+i*.17,.34,.05,.012,0x2d3238)
  }
  b.box('paint',d,x,f+h+.3,w+.24,.6,l+.24,0x767f8d)
  for(let i=0;i<5;i++)b.box('steel',d,x,f+h+.06+i*.12,w+.27,.022,l+.27,0x5d6673)
  b.box('lamp',d,x,f+h-.03,.2,.03,l-1,0xe4ecf4)
  b.box('base',d,x-w*.3,f+.43,.42,.06,l-1.2,0x9aa3a8)
}
