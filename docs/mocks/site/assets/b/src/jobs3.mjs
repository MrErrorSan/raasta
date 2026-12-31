// Round 3's extra parts: youtube.com on the road, and a heavier barrier. node jobs3.mjs <absolute path of assets/b> jobs.json
import {writeFileSync} from 'fs';const o=process.argv[2],J=[];
for(const n of['yo','utu','be'])for(const turn of[0,90])J.push({kind:'wagon',part:'mid',text:n,turn,out:`${o}/w-${n}-${turn}.webp`,q:.9});
for(const[n,text]of[['all-yt','www.youtube.com']])for(const small of[0,1])for(const turn of[0,90])J.push({kind:'whole',text,small,turn,out:`${o}/w-${n}${small?'-s':''}-${turn}.webp`,q:.9});
for(const t of[0,90])J.push({kind:'arm3',turn:t,out:`${o}/arm3-${t}.webp`});
for(const k of['cap3','housing3','cradle3'])J.push({kind:k,out:`${o}/${k}.webp`});
writeFileSync(process.argv[3],JSON.stringify(J));
