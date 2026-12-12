// The browser resolves explicitly selected image files or optionally HTTPS links.
// The Rust runtime receives only bounded JPEG bytes; it never fetches a URL.
const omniPdfImages = {
  async prepare(input, headers) {
    const reveal = document.getElementById('pdf-remote-images').checked;
    const local = [...document.getElementById('pdf-local-images').files];
    const found = await fetch('/api/pdf', {
      method:'POST', headers:{...headers,'X-Omnifile-Images':'list'}, body:input
    });
    if (!found.ok) throw new Error(await found.text());
    const refs = await found.json();
    if (!refs.length) return {input, missing:0};
    const limit = 16 * 1024 * 1024;
    const maxImage = 4 * 1024 * 1024;
    const source = input instanceof Blob ? input : new Blob([input]);
    const encoder = new TextEncoder();
    const entries = [];
    let size = source.size + 8;
    const deadline = AbortSignal.timeout(12000);
    for (let i=0;i<refs.length;i+=4) {
      const group=await Promise.all(refs.slice(i,i+4).map(async url=>{
        try {
          const image=await this.resolve(url,local,reveal,maxImage,deadline);
          return image ? {path:encoder.encode(url), data:await this.jpeg(image)} : null;
        }catch(_error){return null;}
      }));
      for (const entry of group) {
        if (!entry || !entry.data || entry.data.size>maxImage || entry.path.length>16384) continue;
        const n=8+entry.path.length+entry.data.size;
        if(size+n>limit)continue;
        size+=n;
        entries.push(entry);
      }
    }
    if (!entries.length) return {input,missing:refs.length};
    const prefix = this.pair(source.size, entries.length);
    const parts=[prefix,source];
    for (const {path,data} of entries) parts.push(this.pair(path.length,data.size),path,data);
    return {input:new Blob(parts),bundle:true,missing:refs.length-entries.length};
  },
  pair(a,b) {
    const bytes=new ArrayBuffer(8),view=new DataView(bytes);
    view.setUint32(0,a);
    view.setUint32(4,b);
    return bytes;
  },
  async resolve(url, local, remote, limit, signal) {
    if (url.startsWith('data:image/')) {
      if (url.length>limit*1.5) return null;
      const res=await fetch(url,{signal});
      const blob=await res.blob();
      return blob.size<=limit?blob:null;
    }
    if (!/^[a-z][a-z0-9+.-]*:|^\/\//i.test(url)) {
      const name=decodeURIComponent(url.split(/[?#]/)[0].split('/').pop());
      const files=local.filter(file=>file.name===name&&file.size<=limit);
      return files.length===1?files[0]:null;
    }
    if (!remote || !url.startsWith('https://')) return null;
    let target=new URL(url);
    if(target.username||target.password)return null;
    // docs.rs crate badges redirect to Shields; the intermediate redirect does not allow CORS.
    const docsBadge=target.origin==='https://docs.rs' && !target.search
      ? target.pathname.match(/^\/([A-Za-z0-9_-]+)\/badge\.svg$/) : null;
    if(docsBadge)target=new URL('https://img.shields.io/docsrs/'+docsBadge[1]+'/latest');
    const res=await fetch(target,{
      mode:'cors',credentials:'omit',referrerPolicy:'no-referrer',signal
    });
    const kind=res.headers.get('Content-Type')?.split(';')[0]||'';
    const len=Number(res.headers.get('Content-Length'));
    if(!res.ok||!kind.startsWith('image/')||!res.body||len>limit)return null;
    const reader=res.body.getReader(), chunks=[];
    let size=0;
    for(;;) {
      const {value,done}=await reader.read();
      if(done)break;
      size+=value.length;
      if(size>limit){await reader.cancel();return null;}
      chunks.push(value);
    }
    return new Blob(chunks,{type:kind});
  },
  async jpeg(blob) {
    const url=URL.createObjectURL(blob);
    try {
      const img=new Image();
      img.src=url;
      await img.decode();
      if(!img.naturalWidth||!img.naturalHeight)return null;
      const scale=Math.min(1,1800/img.naturalWidth,1800/img.naturalHeight);
      const canvas=document.createElement('canvas');
      canvas.width=Math.max(1,Math.round(img.naturalWidth*scale));
      canvas.height=Math.max(1,Math.round(img.naturalHeight*scale));
      const ctx=canvas.getContext('2d',{alpha:false});
      if(!ctx)return null;
      ctx.fillStyle='#fff';
      ctx.fillRect(0,0,canvas.width,canvas.height);
      ctx.drawImage(img,0,0,canvas.width,canvas.height);
      return await new Promise(resolve=>canvas.toBlob(resolve,'image/jpeg',0.94));
    }finally{URL.revokeObjectURL(url);}
  }
};
