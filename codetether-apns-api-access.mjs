// Read-only Apple provisioning access probe. Credentials remain in memory.
import {execFileSync} from 'node:child_process';
import {sign} from 'node:crypto';
try {
 const s=JSON.parse(execFileSync('vault',['kv','get','-format=json','secret/codetether/ios-api-key'],{encoding:'utf8',stdio:['ignore','pipe','pipe']})).data.data;
 const field=Object.keys(s).find(k=>/^AuthKey_[A-Z0-9]+\.p8$/.test(k));
 const enc=o=>Buffer.from(JSON.stringify(o)).toString('base64url');
 const now=Math.floor(Date.now()/1000);
 const raw=`${enc({alg:'ES256',kid:field.slice(8,-3),typ:'JWT'})}.${enc({iss:s.issuer_id,iat:now,exp:now+300,aud:'appstoreconnect-v1'})}`;
 const jwt=`${raw}.${sign('sha256',Buffer.from(raw),{key:s[field],dsaEncoding:'ieee-p1363'}).toString('base64url')}`;
 for(const url of ['https://developer.apple.com/services-account/v1/certificates?limit=1','https://api.appstoreconnect.apple.com/v1/certificates?filter[certificateType]=APPLE_PUSH_SERVICES&limit=1']) {
  const r=await fetch(url,{headers:{Authorization:`Bearer ${jwt}`,Accept:'application/json'},redirect:'manual',signal:AbortSignal.timeout(20000)});
  let data={};try{data=await r.json();}catch{}
  console.log(JSON.stringify({endpoint:url,status:r.status,errors:data.errors?.map(e=>({status:e.status,code:e.code,title:e.title})),resultCode:data.resultCode}));
 }
} catch { console.log('{"status":"access_probe_failed"}');process.exitCode=1;}
