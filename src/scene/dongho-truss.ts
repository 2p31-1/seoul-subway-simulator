// Dongho Bridge. Distances in projected metres from the north abutment
// used by han-crossings. The six long river spans and five high points
// are estimated from Esri World Imagery and Donghodaegyo_1/2.jpg on
// Wikimedia Commons. For the Warren profile see AKS article E0016893.
export const donghoPiers=[25,108,180,241,301,350,415,495,575,655,728,795,843,903,963,1023,1084,1165,1204,1264]

type Beam=(d:number,x:number,y:number,end:number,endX:number,endY:number,
           w:number,h:number,colour:number)=>void

// Both the active Line 3 model and the distant silhouette use the same
// centreline, crown locations and railhead clearance. Panel count,
// joint detail and overhead bracing change with viewing distance.
export function donghoTruss(beam:Beam,coarse:boolean){
  const orange=0xe27e33,shade=0xbd5622
  const half=4.95,base=.33
  const sides=[-half,half]
  const intervals=coarse?4:10
  for(let i=5;i<11;i++){
    const a=donghoPiers[i],b=donghoPiers[i+1]
    const at=(j:number)=>a+(b-a)*j/intervals
    const top=(j:number)=>{
      const t=j/intervals
      return 8.9+6.2*((i===5?0:(1-t)**4)+(i===10?0:t**4))
    }
    const web=coarse?.92:.44,chord=coarse?1.27:.64
    for(const x of sides){
      beam(a,x,base,b,x,base,.65,.49,shade)
      for(let j=0;j<intervals;j++){
        const d=at(j),next=at(j+1)
        // The end frames lean in towards the first overhead tie.
        const entry=i===5&&!j,exit=i===10&&j===intervals-1
        if(!entry&&!exit)beam(d,x,top(j),next,x,top(j+1),chord,chord,orange)
        const width=entry||exit?chord:web
        beam(d,x,j%2?top(j):base,next,x,j%2?base:top(j+1),width,width,orange)
        if(!coarse&&!entry&&j%2===0){
          beam(d,x,base,d,x,top(j),.36,.39,shade)
          // Gussets at the lower Warren nodes stay within the chord width.
          beam(d-.78,x,base+.38,d+.78,x,base+.38,.64,.82,orange)
        }
      }
    }
    if(coarse)continue
    for(let j=i===5?1:0;j<intervals;j++){
      beam(at(j),-half,top(j),at(j),half,top(j),.45,.48,orange)
      if(i===10&&j===intervals-1)continue
      for(const x of sides)beam(at(j),x,top(j),at(j+1),-x,top(j+1),.19,.21,shade)
    }
  }
}
