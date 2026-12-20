// The part of Playwright's interface which the reference scripts need, for the
// WebKit of this Mac. Phones with iOS run the same engine; Chromium lays out
// lines differently. It opens no window.
import {execFileSync,spawn} from 'node:child_process'
import {createServer} from 'node:http'
import {mkdtempSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {dirname,join} from 'node:path'
import {createInterface} from 'node:readline'
import {fileURLToPath} from 'node:url'

const source=join(dirname(fileURLToPath(import.meta.url)),'webkit.swift')
const sides=['top','right','bottom','left']

export function launchWebKit(){
  const folder=mkdtempSync(join(tmpdir(),'webkit-')),binary=join(folder,'webkit')
  execFileSync('swiftc',['-O',source,'-o',binary],{stdio:['ignore','ignore','inherit']})
  return {
    async newContext({viewport,deviceScaleFactor,contrast}){
      const child=spawn(binary,[String(deviceScaleFactor)],{stdio:['pipe','pipe','ignore']})
      const waiting=[]
      createInterface({input:child.stdout}).on('line',line=>waiting.shift()?.(JSON.parse(line)))
      child.on('exit',()=>{for(const w of waiting.splice(0))w({error:'WebKit ended'})})
      const ask=async c=>{
        const answer=new Promise(r=>waiting.push(r))
        child.stdin.write(JSON.stringify(c)+'\n')
        const {error,value}=await answer
        if(error)throw Error(error)
        return value==null?undefined:JSON.parse(value)
      }
      // A Mac has neither fingers nor covered edges.
      const phone=text=>text.replace(/\((any-)?pointer:\s*coarse\)/g,'(min-width:1px)').replace(/env\(safe-area-inset-(\w+)\)/g,'var(--inset-$1,0px)')
        .replace(/\(prefers-contrast:\s*more\)/g,contrast==='more'?'(min-width:1px)':'(max-width:0px)')
      let answer,first=''
      const server=createServer((req,res)=>answer({
        request:()=>({url:()=>'http://ui.test'+req.url}),
        fulfill({status=200,body,contentType='text/plain'}){
          if(/html/.test(contentType))body=body.replace('<head>',()=>'<head>'+first)
          res.writeHead(status,{'content-type':contentType+(/image|font|wasm/.test(contentType)?'':';charset=utf-8')})
          res.end(/html|css|javascript/.test(contentType)?phone(String(body)):body)
        }
      }))
      await new Promise(r=>server.listen(0,'127.0.0.1',r))
      const call=(f,a)=>`(${f})(${JSON.stringify(a)??''})`
      // A new page forgets the edges which the phone covers.
      let edges=[]
      const cover=()=>page.evaluate(v=>{for(const [k,n] of v)document.documentElement.style.setProperty('--inset-'+k,n+'px')},edges)
      const page={
        on(){},setDefaultTimeout(){},
        async route(_,f){answer=f},
        async addInitScript(f,a){
          // Nothing is ever presented, so there are no frames either.
          first+=`<script>window.requestAnimationFrame=f=>setTimeout(()=>f(performance.now()),16);${call(f,a)}</script>`
        },
        goto:async()=>{await ask({go:`http://127.0.0.1:${server.address().port}/`});await cover()},
        // A text is a program, not a function.
        evaluate:(f,a)=>ask({js:typeof f==='string'?`(0,eval)(${JSON.stringify(f)})`:call(f,a)}),
        waitForSelector:s=>page.evaluate(async s=>{for(let i=0;!document.querySelector(s);i++){if(i>600)throw Error('no '+s);await new Promise(r=>setTimeout(r,50))}},s),
        addStyleTag:({content})=>page.evaluate(text=>{const e=document.createElement('style');e.textContent=text;document.head.append(e)},content),
        waitForTimeout:ms=>new Promise(r=>setTimeout(r,ms)),
        setViewportSize:({width,height})=>ask({size:[width,height]})
      }
      await page.setViewportSize(viewport)
      return {
        newPage:async()=>page,
        newCDPSession:async()=>({send:(_,{insets})=>{edges=sides.map(k=>[k,insets[k]]);return cover()}}),
        async close(){child.stdin.end();server.close();server.closeAllConnections()}
      }
    },
    async close(){rmSync(folder,{recursive:true,force:true})}
  }
}
