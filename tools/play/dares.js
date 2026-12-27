// node tools/play/dares.js 0 3 : runs the trials of lands 0 and 3 by itself,
// drives off the shades round a beacon, and sees off the great one, with the
// works in WORKS ('{"lantern":2}'), and says how each went. ROUND=20000 runs
// the round of that day in place of the trials; K=1,2 only those trials.
(async()=>{const {start}=require('./lib');const only=(process.env.ONLY||'trials,keepers,great').split(',');
for(const L of process.argv.slice(2))for(const last of [false,true]){if(only.includes('great')?!last&&only.length<2:last)continue;const lit=last?Array(6).fill(true):[true,false,false,false,false,false];
const g=await start('land='+L,[640,360],{kept:{land:+L,told:{},lands:{[L]:{lit}},pack:{open:Array(6).fill(true),works:JSON.parse(process.env.WORKS||'{}'),glims:200}}});const P=g.page;
await P.evaluate(()=>{const S=stage;S.play.blind(true);window.evs=[];const D=1/30;let n=0;
 window.N=()=>[0,0,0,0,0,0,0,0,0];window.wrap=a=>Math.atan2(Math.sin(a),Math.cos(a));
 window.step=async w=>{const t=S.frame(D,w||N());evs.push(...t.events.filter(e=>!e.startsWith('sound')&&!e.startsWith('save')));if(++n%25===0)await new Promise(r=>setTimeout(r,0));return t};
 window.dist=b=>Math.hypot(b[0]-S.told.at[0],b[2]-S.told.at[1]);window.dir=b=>Math.atan2(b[0]-S.told.at[0],b[2]-S.told.at[1]);
 // (Twice: the second time on to the land that has come.)
 window.go=async(x,z)=>{for(let n=0;n<2;n++){S.play.put(x,z);for(let i=0,k=0;i<900&&(k<12||n<1&&i<150);i++){const t=S.frame(.004,N());if(t.ready)k++;await new Promise(r=>setTimeout(r,12))}}};
 window.press=async k=>{const w=N();w[k]=1;await step();await step(w);await step()};
});
const out=[];
if(!last&&only.includes('trials'))for(const k of (process.env.K||'0,1,2').split(',').map(Number))out.push(await P.evaluate(async([k,day])=>{const S=stage;let c=S.plan.dares.courses[k];if(day){S.ask('dares',{day});const r=S.ask('dares',{trials:1}).said.round;if(r.k!==k)return 'not today: '+k;const q=[c.start,...c.gates.map(g=>g.at)].reverse();if(r.how.includes('wrong'))c={by:c.by,start:c.start,gates:q.slice(1).map(at=>({at}))};evs.push('dares:'+r.how)}if(!c)return 'no trial '+k;
 await go(c.start[0],c.start[2]);for(let i=0;i<200&&!/bronze|best/.test(S.told.prompt||'');i++){if(i===60)await go(c.start[0],c.start[2]);await step()}const top0=[S.told.at,S.told.up,S.told.way,S.told.prompt];await press(day?8:6);if(!S.told.parts.dares?.run)return c.by+' did not begin: '+JSON.stringify([top0,c.start]);
 let t=0,top=0,near=1e9,since=0,was;for(;t<400;t+=1/30){const r=S.told.parts.dares?.run;if(!r)break;const q=c.gates[Math.min(r.gate,c.gates.length-1)].at,w=N();
  if(c.by==='foot'){if(dist(q)<near-1){near=dist(q);since=0}else if(q!==was){was=q;near=dist(q);since=0}else since+=1/30;const v=dir(q)-S.told.view+(since>2.5&&since%2<1?1.3:0);w[0]=Math.sin(v);w[1]=Math.cos(v);w[5]=1;w[4]=since>1&&since%1<.1?1:0;if(since>12)since=0}
  else{const e=wrap(dir(q)-S.told.facing);w[0]=Math.max(-1,Math.min(1,e*2.2));
   if(c.by==='glider'){const dy=q[1]-1.4-S.told.up,d=Math.max(dist(q),1),gust=S.told.gusts>=1;const fall=(-dy+(gust?3.5:0))/Math.max(d,20),b=11*fall,z=b*b+24*(13*fall-.6);w[1]=fall<.02&&!gust?-.6:z>0?Math.max(0,Math.min(1,(b+Math.sqrt(z))/12)):0;w[5]=gust&&dy>1.5&&d>12&&t%.7<.05?1:0}
   else{w[1]=Math.abs(e)>1.2?.4:1;w[5]=1}}
  await step(w);top=Math.max(top,S.told.speed);if(S.told.way==='foot'&&c.by!=='foot'&&r.ready<=0&&t>5)break}
 const e=evs.splice(0),done=[e.find(x=>x.startsWith('dares:round')),e.find(x=>x.startsWith('dares:done'))].filter(x=>x).join(' ');
 return `${c.by} ${done||'not finished at '+S.told.parts.dares?.run?.gate+' of '+c.gates.length+' as '+S.told.way+' after '+t.toFixed(0)+' s, '+Math.round(dist(c.gates[0].at))+' m from the first: '+e.join(' ')} missed ${e.filter(x=>x==='dares:missed').length}, top speed ${top.toFixed(1)}, ${e.filter(x=>x.startsWith('given')).join(' ')}`},[k,+process.env.ROUND||0]));
// Every beacon that shades keep, coming back as often as the light goes out.
// MEEK=1 never throws any: that has to get there in the end as well.
if(!last&&only.includes('keepers'))for(const k of [1,2,3,5]){if(k===2&&await P.evaluate('stage.plan.afloat'))continue;out.push('keepers: '+await P.evaluate(async([k,meek])=>{const S=stage;S.ask('dares',{leave:1});const b=S.plan.beacons[k];evs.splice(0);let t=0,low=1e9,tries=0,hint='',said='';
 for(;tries<12;){tries++;await go(b[0]+20,b[2]);let out=false;const t0=t;
  for(;t-t0<120;t+=1/30){const n=S.told.parts.dares?.near,w=N(),kept=S.told.goal==='See off the shades';if(kept)hint=S.told.hint;
   if(n&&!meek&&(kept||dist([n[0],0,n[1]])<13)){const a=[n[0],0,n[1]];w[2]=wrap(dir(a)-S.told.view)*.3;if(dist(a)<13)w[8]=1;else{const v=dir(a)-S.told.view;w[0]=Math.sin(v);w[1]=Math.cos(v)}}
   else{if(dist(b)<3&&!kept)break;const v=dir(b)-S.told.view;if(dist(b)>=3){w[0]=Math.sin(v);w[1]=Math.cos(v)}}
   await step(w);if(S.told.prompt?.startsWith('Too dark'))said=S.told.prompt;low=Math.min(low,S.told.light);if(evs.some(e=>e.startsWith('snuffed'))){out=true;evs.splice(0);break}}
  if(!out)break}
 await step();return `beacon ${k}, ${tries} tries, ${t.toFixed(0)} s, light at lowest ${low.toFixed(0)}: prompt ${S.told.prompt}; was told "${said}", "${hint}"`},[k,!!process.env.MEEK]))}
if(last)out.push('great: '+await P.evaluate(async()=>{const S=stage,A=S.plan.dares.arena;await go(A[0],A[2]);evs.splice(0);for(let i=0;i<200&&!S.told.prompt?.includes('all out');i++)await step();await press(6);let t=0,low=1e9;const hurts=()=>evs.filter(e=>e==='dares:hurt').length;
 for(;t<300;t+=1/30){const g=S.told.parts.dares?.great;if(!g)break;const w=N();
  if(g.torn){const a=[g.at[0],0,g.at[1]];w[2]=wrap(dir(a)-S.told.view)*.4;w[8]=1;if(dist(a)>9){w[1]=1}}
  else{const m=S.told.marks.find(m=>m.goal);if(m){w[0]=Math.sin(m.bearing);w[1]=Math.cos(m.bearing);w[5]=1;if(S.told.prompt?.includes('lamp'))w[6]=Math.round(t*30)%4===0?1:0}
   if(Math.round(t*30)%37<2)w[4]=1}
  await step(w);if(S.told.light>0)low=Math.min(low,S.told.light)}
 for(let i=0;i<20;i++)await step();const e=evs.splice(0);
 return `${t.toFixed(0)} s, hurt ${e.filter(x=>x==='dares:hurt').length}, light at lowest ${low.toFixed(0)}: ${e.filter(x=>/won|beaten|left|given|snuffed|phase|closed/.test(x)).join(' ')}`}));
console.log('LAND',L+'\n  '+out.join('\n  '),'\n ',await P.evaluate('stage.told.error'));await g.close()}
})().catch(e=>{console.log('FAIL',e);process.exit(1)})
