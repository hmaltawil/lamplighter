const http=require('http'),fs=require('fs'),path=require('path');const {chromium}=require('playwright');
const root=path.join(__dirname,'../../dist');
const types={'.html':'text/html','.js':'text/javascript','.css':'text/css','.wasm':'application/wasm'};
exports.start=async(q,size=[960,540],opts={})=>{
  const s=http.createServer((r,w)=>{const p=path.join(root,r.url.split('?')[0].replace(/\/$/,'/index.html'));if(!fs.existsSync(p)){w.writeHead(404);return w.end()}w.writeHead(200,{'content-type':types[path.extname(p)]});fs.createReadStream(p).pipe(w)}).listen(0);
  const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});
  const page=await b.newPage({viewport:{width:size[0],height:size[1]},...(opts.page||{})});
  page.on('console',m=>{const t=m.text();if(!/GPU stall|swiftshader|GL Driver/i.test(t))console.log('['+m.type()+']',t.slice(0,600))});
  page.on('pageerror',e=>console.log('PAGEERR',(e.stack||e.message).slice(0,600)));
  const t0=Date.now();
  await page.addInitScript(k=>{localStorage.setItem('lamplighter.1',JSON.stringify(k))},opts.kept||{});
  await page.goto(`http://localhost:${s.address().port}/?still&${q}`);
  await page.waitForFunction('window.stage||document.getElementById("trouble").hidden===false',{timeout:90000});
  console.log('stage',Date.now()-t0);
  // small and quick until the land is there
  await page.evaluate(async()=>{const S=window.stage;if(!S)throw document.getElementById('trouble').textContent;const c=S.canvas,w=c.width,h=c.height;c.width=64;c.height=36;S.play.quality(0,0.5);S.play.blind(true);
    for(let i=0;i<900&&!S.there;i++){S.frame(0.016,[0,0,0,0,0,0,0,0]);await new Promise(r=>setTimeout(r,25))}
    S.play.blind(false);c.width=w;c.height=h;S.play.quality(2,1);for(let i=0;i<3;i++)S.frame(0.01,[0,0,0,0,0,0,0,0]);});
  console.log('there',await page.evaluate('stage.there'),Date.now()-t0);
  return {page,shot:async(f)=>{const d=await page.evaluate('stage.canvas.toDataURL("image/jpeg",0.85)');fs.writeFileSync(f,Buffer.from(d.split(',')[1],'base64'))},
   run:(n,w=[0,0,0,0,0,0,0,0],dt=1/30,fast=true)=>page.evaluate(async([n,w,dt,fast])=>{const S=stage,c=S.canvas,W=c.width,H=c.height;if(fast&&n>4)S.play.blind(true);let ev=[];for(let i=0;i<n;i++){if(i==n-4)S.play.blind(false);const t=S.frame(dt,w);ev.push(...t.events);if(i%20==0)await new Promise(r=>setTimeout(r,1))}const t=S.told;return {way:t.way,at:t.at.map(Math.round),speed:+t.speed.toFixed(1),height:+t.height.toFixed(1),gusts:+t.gusts.toFixed(1),prompt:t.prompt,goal:t.goal,timer:t.timer,lit:t.lit.join(''),ev:[...new Set(ev)].join(' '),hour:t.hour,err:t.error}},[n,w,dt,fast]),
   close:async()=>{await b.close();s.close()}};
};
