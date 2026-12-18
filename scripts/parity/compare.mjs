// Image metrics and composites, evaluated on canvases in the same headless
// browser. No image library is needed.
import {readFile,writeFile} from 'node:fs/promises'

export async function openComparer(browser){
  const page=await (await browser.newContext()).newPage()
  await page.setContent('<html lang="ko"><body></body></html>')
  return page
}
const url=async file=>'data:image/'+(file.endsWith('.png')?'png':'jpeg')+';base64,'+(await readFile(file)).toString('base64')

export async function compare(page,{web,metal,title,notes},out){
  const result=await page.evaluate(analyse,{a:await url(web),b:metal&&await url(metal),title,notes})
  const save=(name,data)=>writeFile(out+'/'+name+'.jpg',Buffer.from(data.split(',')[1],'base64'))
  await save('compare',result.composite)
  if(metal){await save('metal',result.metal);await save('diff',result.heat)}
  return result.metrics
}

async function analyse({a,b,title,notes}){
  const load=src=>new Promise((ok,no)=>{const i=new Image();i.onload=()=>ok(i);i.onerror=()=>no(Error('image'));i.src=src})
  const surface=(w,h)=>{const c=document.createElement('canvas');c.width=w;c.height=h;return c}
  const draw=(image,w,h)=>{
    const c=surface(w,h),x=c.getContext('2d',{willReadFrequently:true})
    x.imageSmoothingQuality='high';x.drawImage(image,0,0,w,h)
    return c
  }
  const pixels=c=>c.getContext('2d').getImageData(0,0,c.width,c.height).data
  const luma=p=>{const y=new Float64Array(p.length/4);for(let i=0;i<y.length;i++)y[i]=.2126*p[4*i]+.7152*p[4*i+1]+.0722*p[4*i+2];return y}
  // Mean structural similarity over 8 px windows, every 4 px.
  function ssim(p,q,w,h){
    const sum=f=>{
      const s=new Float64Array((w+1)*(h+1))
      for(let y=0;y<h;y++)for(let x=0,row=0;x<w;x++){row+=f(y*w+x);s[(y+1)*(w+1)+x+1]=s[y*(w+1)+x+1]+row}
      return (x,y)=>(s[(y+8)*(w+1)+x+8]-s[y*(w+1)+x+8]-s[(y+8)*(w+1)+x]+s[y*(w+1)+x])/64
    }
    const A=sum(i=>p[i]),B=sum(i=>q[i]),AA=sum(i=>p[i]*p[i]),BB=sum(i=>q[i]*q[i]),AB=sum(i=>p[i]*q[i])
    let total=0,n=0
    for(let y=0;y+8<=h;y+=4)for(let x=0;x+8<=w;x+=4){
      const u=A(x,y),v=B(x,y),s=AA(x,y)-u*u,t=BB(x,y)-v*v,c=AB(x,y)-u*v
      total+=(2*u*v+6.5025)*(2*c+58.5225)/((u*u+v*v+6.5025)*(s+t+58.5225));n++
    }
    return total/n
  }
  const lab=(p,i)=>{
    const f=v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4}
    const r=f(p[i]),g=f(p[i+1]),bl=f(p[i+2]),k=t=>t>.008856?Math.cbrt(t):7.787*t+16/116
    const x=k((.4124*r+.3576*g+.1805*bl)/.9505),y=k(.2126*r+.7152*g+.0722*bl),z=k((.0193*r+.1192*g+.9505*bl)/1.089)
    return [116*y-16,500*(x-y),200*(y-z)]
  }
  const A=await load(a),B=b&&await load(b),w=A.width,h=A.height
  if(B&&(B.width!==w||B.height!==h))throw Error('size '+w+'x'+h+' / '+B.width+'x'+B.height)
  const ca=draw(A,w,h),cb=B&&draw(B,w,h)
  let metrics={},heat,metal
  if(B){
    const p=pixels(ca),q=pixels(cb),s=4,sw=w/s|0,sh=h/s|0
    const sp=pixels(draw(A,sw,sh)),sq=pixels(draw(B,sw,sh))
    const map=surface(w/2|0,h/2|0),mx=map.getContext('2d'),image=mx.createImageData(map.width,map.height)
    let mae=0
    for(let i=0;i<p.length;i+=4)mae+=Math.abs(p[i]-q[i])+Math.abs(p[i+1]-q[i+1])+Math.abs(p[i+2]-q[i+2])
    for(let y=0;y<map.height;y++)for(let x=0;x<map.width;x++){
      const i=(y*2*w+x*2)*4,j=(y*map.width+x)*4
      const d=Math.max(...[0,1,2].map(k=>Math.abs(p[i+k]-q[i+k])))*2
      image.data.set([Math.min(255,d*1.5),Math.max(0,Math.min(255,d*1.5-180)),Math.max(0,90-d),255],j)
    }
    mx.putImageData(image,0,0)
    let delta=0,la=0,lb=0
    const mean=[0,0,0,0,0,0]
    for(let i=0;i<sp.length;i+=4){
      const u=lab(sp,i),v=lab(sq,i)
      delta+=Math.hypot(u[0]-v[0],u[1]-v[1],u[2]-v[2]);la+=u[0];lb+=v[0]
      for(let k=0;k<3;k++){mean[k]+=sp[i+k];mean[3+k]+=sq[i+k]}
    }
    const n=sp.length/4
    metrics={ssim:ssim(luma(p),luma(q),w,h),layout:ssim(luma(sp),luma(sq),sw,sh),mae:mae/(p.length*.75),deltaE:delta/n,
      lightness:[la/n,lb/n],meanWeb:mean.slice(0,3).map(v=>Math.round(v/n)),meanMetal:mean.slice(3).map(v=>Math.round(v/n))}
    heat=map.toDataURL('image/jpeg',.85);metal=cb.toDataURL('image/jpeg',.94)
  }
  const pw=1080,ph=Math.round(pw*h/w),bar=46,c=surface(pw*2+6,ph+bar),x=c.getContext('2d')
  x.fillStyle='#11161d';x.fillRect(0,0,c.width,c.height)
  x.imageSmoothingQuality='high';x.drawImage(A,0,bar,pw,ph)
  if(B)x.drawImage(B,pw+6,bar,pw,ph)
  else{
    x.fillStyle='#39414c';x.fillRect(pw+6,bar,pw,ph);x.fillStyle='#f5c86a';x.font='600 44px sans-serif';x.textAlign='center'
    x.fillText('Metal 미구현',pw*1.5+6,bar+ph/2);x.textAlign='left'
  }
  x.fillStyle='#fff';x.font='600 20px sans-serif';x.fillText('WEB  '+title,12,30)
  const score=B?`SSIM ${metrics.ssim.toFixed(3)}  구도 ${metrics.layout.toFixed(3)}  ΔE ${metrics.deltaE.toFixed(1)}  L ${metrics.lightness.map(v=>v.toFixed(0)).join('→')}`:''
  x.fillText('METAL  '+score+(notes?'  '+notes:''),pw+18,30,pw-30)
  return {metrics,heat,metal,composite:c.toDataURL('image/jpeg',.88)}
}
