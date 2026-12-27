(async()=>{const {start}=require('./lib');for(const L of process.argv.slice(2)){const g=await start('land='+L,[640,360],{kept:{told:{}}});const P=g.page;
// (The letter it all begins with is read and put away first.)
for(let i=0;i<14;i++){await g.run(1,[0,0,0,0,0,0,1,0]);await g.run(6)}

console.log('LAND',L);
await P.evaluate(()=>{const c=stage.canvas;stage.play.blind(true);
 window.evs=[];const D=0.1;const wrap=a=>Math.atan2(Math.sin(a),Math.cos(a));
 window.step=async w=>{const t=stage.frame(D,w);evs.push(...t.events.filter(e=>!e.startsWith('sound')));if(++window.nn%4==0)await new Promise(r=>setTimeout(r,0));return t};window.nn=0;
 window.dist=b=>{const t=stage.told;return Math.hypot(b[0]-t.at[0],b[2]-t.at[1])};
 window.dir=b=>{const t=stage.told;return Math.atan2(b[0]-t.at[0],b[2]-t.at[1])};
 window.walk=async(b,near,max,o={})=>{let t0=0,stuck=0,last=dist(b),jumps=0,side=0;for(;t0<max&&dist(b)>near;t0+=D){let a=dir(b)+(side>0?1.2*(jumps%2?1:-1):0);side-=D;const v=wrap(a-stage.told.view);let j=0;stuck+=D;if(stuck>2){if(last-dist(b)<1.5){j=1;jumps++;side=jumps>1?1.5:0}stuck=0;last=dist(b)}
   await step([Math.sin(v),Math.cos(v),0,0,j,1,0,0])}return {s:Math.round(t0),left:Math.round(dist(b)),jumps,way:stage.told.way}};
 // Shades keep a beacon dark: throw light at them until they go.
 window.drive=async b=>{let t=0;const still=()=>step([0,0,0,0,0,0,0,0,0]);if(b&&stage.told.way==='glide'){await step([0,0,0,0,1,0,0,0,0]);for(let i=0;i<60&&stage.told.way==='glide'||i<20;i++)await still()}
  for(;t<60;t+=D){await still();const n=stage.told.parts.dares?.near,far=!n||dist([n[0],0,n[1]])>24;if(far){if(!b||!stage.told.prompt?.startsWith('Too dark')&&dist(b)<4)break;t+=(await walk(b,3,20)).s+D;if(!stage.told.prompt?.startsWith('Too dark'))break;continue}
   const a=[n[0],0,n[1]],v=dir(a)-stage.told.view,w=[0,0,lk(v),0,0,0,0,0,0];if(dist(a)<12)w[8]=1;else{w[0]=Math.sin(v);w[1]=Math.cos(v);w[2]=0}for(let i=0;i<3;i++){await step(w);w[2]=0}}return t};
 window.act=async(b)=>{await step([0,0,0,0,0,0,0,0]);if(await drive(b)&&b)await walk(b,3.5,60);await step([0,0,0,0,0,0,0,0]);const p=stage.told.prompt;await step([0,0,0,0,0,0,1,0]);await step([0,0,0,0,0,0,0,0]);const e=evs.splice(0);return p+' -> '+[...new Set(e)].join(' ')};
 window.lk=wrap;
});
const E=(f,...a)=>P.evaluate(f,...a);const plan=await E(()=>stage.plan);
const go=async(k,near=4,max=240)=>{await E(async([b,m])=>{if(stage.told.way!=='glide'){await walk(b,16,m);await drive()}},[plan.beacons[k],max]);console.log(' beacon',k,JSON.stringify(await E(([b,n,m])=>walk(b,n,m),[plan.beacons[k],near,max])),await E(b=>act(b),plan.beacons[k]))};
await go(0);await go(1);
// the rings
if(plan.rings.length){const r=await E(async()=>{const R=stage.plan.rings,B=stage.plan.beacons;const log=[];
  // face the first ring, run and jump twice
  let b=R[0];for(let i=0;i<6;i++){const v=lk(dir(b)-stage.told.view);await step([Math.sin(v),Math.cos(v),0,0,0,1,0,0])}
  const v=lk(dir(b)-stage.told.view);await step([Math.sin(v),Math.cos(v),0,0,1,0,0,0]);await step([Math.sin(v),Math.cos(v),0,0,0,0,0,0]);await step([Math.sin(v),Math.cos(v),0,0,0,0,0,0]);await step([0,1,0,0,1,0,0,0]);
  log.push(stage.told.way,'up',Math.round(stage.told.up),'ring0',Math.round(b[1]));
  let k=0,t=0;let best=1e9;for(;t<150&&k<R.length&&stage.told.way=='glide';t+=.1){b=R[k];const e=lk(dir(b)-stage.told.facing);const dy=b[1]-1.4-stage.told.up,d=dist(b);const want=dy/Math.max(d,1);const y=want<-.22?Math.min(1,(-want-.12)*2.6):want>-.09?-1:0;
    const T=await step([Math.max(-1,Math.min(1,e*2)),y,0,0,0,(dy>6&&stage.told.gusts>=1&&t%2<.1)?1:0,0,0]);best=Math.min(best,Math.hypot(d,dy));if(evs.some(x=>x.startsWith('ring:'+(k+1)))||(Math.abs(e)>1.7&&d<40)){log.push(k+':'+best.toFixed(1)+'@'+Math.round(stage.told.up));best=1e9;k++}}
  return log.join(' ')+' t='+Math.round(t)+' '+evs.splice(0).filter(e=>e.startsWith('ring')).join(' ')+' way '+stage.told.way});console.log(' rings',r)}
// fly on / walk to the sky one
// (come down first: over the beacon and still flying there is nothing to press)
await E(async()=>{const b=stage.plan.beacons[3];await walk(b,8,60);for(let i=0;i<300&&stage.told.way=='glide';i++)await step([0,.6,0,0,0,0,0,0])});
await go(3,4,120);
// courier
console.log(' ember',JSON.stringify(await E(async()=>{stage.play.put(stage.plan.ember[0]-3,stage.plan.ember[2]);for(let i=0;i<80;i++){await step([0,0,0,0,0,0,0,0]);await new Promise(r=>setTimeout(r,20))}return await act()})));
console.log(' run',JSON.stringify(await E(async()=>{const b=stage.plan.beacons[4],rd=stage.play.road();const n=rd.length/2;const near=(x,z)=>{let m=1e18,k=0;for(let i=0;i<n;i++){const d=(rd[2*i]-x)**2+(rd[2*i+1]-z)**2;if(d<m){m=d;k=i}}return k};
  await step([0,0,0,0,0,0,0,1]);const end=near(b[0],b[2]);let t=0;for(;t<130&&!stage.told.lit[4]&&stage.told.timer!=null||t<1;t+=.1){const i=near(stage.told.at[0],stage.told.at[1]);const q=dist(b)<45?[b[0],0,b[2]]:(()=>{let j=i+3;if(((end-i+n)%n)>n/2)j=i-3;j=(j+n)%n;return[rd[2*j],0,rd[2*j+1]]})();const e=lk(dir(q)-stage.told.facing);if(Math.abs(t%6)<.1)(window.tr=window.tr||[]).push(stage.told.at.map(Math.round)+' v'+Math.round(stage.told.speed)+' i'+i+' e'+e.toFixed(1));await step([Math.max(-1,Math.min(1,e*2.2)),Math.abs(e)>1.2?.4:1,0,0,0,1,0,0])}
  return {t:Math.round(t),left:Math.round(dist(b)),lit:stage.told.lit[4],way:stage.told.way,ev:evs.splice(0).join(' '),tr:stage.told.lit[4]?0:window.tr[2]}})));
await E(async()=>{stage.play.put(stage.plan.start[0],stage.plan.start[2]);for(let i=0;i<80;i++){await step([0,0,0,0,0,0,0,0]);await new Promise(r=>setTimeout(r,20))}});
await go(2,plan.afloat?8:4,150);
console.log(' wisps',JSON.stringify(await E(async()=>{let T=0;const left=stage.plan.wisps.slice();while(left.length&&T<260){left.sort((a,b)=>dist(a)-dist(b));const w=left.shift();const r=await walk(w,1.2,30);T+=r.s;(window.wl=window.wl||[]).push(r.way+r.s+'s'+Math.round(stage.told.up-w[1]));if(r.left>2)left.push(w)}return {T,ev:evs.splice(0).filter(e=>/wisp|note/.test(e)).join(' ')+window.wl.join(' ')}})));
await go(5);
console.log(' end',JSON.stringify(await E(()=>({lit:stage.told.lit,goal:stage.told.goal,err:stage.told.error}))));
await g.close();}
})().catch(e=>{console.log('FAIL',e);process.exit(1)})
