// Line 4 and the Suin-Bundang Line call at the same eight stations between
// Hanyang University at Ansan and Oido. Roofs, floors and fronts are read once
// under the number of line 4.
const shared:Readonly<Record<string,string>>={
  K251:'449',K252:'450',K253:'451',K254:'452',K255:'453',K256:'454',K257:'455',K258:'456'
}
export const stationKey=(route:string,code:string)=>
  route==='Kd'&&shared[code]?'K4/'+shared[code]:route+'/'+code
