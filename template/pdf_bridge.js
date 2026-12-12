// The standalone HTML never claims to convert PDF without the native runtime.
const omniPdf = {
  file: null,
  result: null,
  generation: 0,
  maxBytes: 16 * 1024 * 1024,
  enabled() {
    return window.__omniBootstrap?.pdf === true && location.protocol === 'http:'
      && location.hostname === '127.0.0.1';
  },
  init() {
    const enabled = this.enabled();
    for (const id of ['from-format', 'to-format']) {
      document.querySelector('#' + id + ' option[value="pdf"]').disabled = !enabled;
      document.getElementById(id).addEventListener('change', () => this.updateOcr());
    }
    this.updateOcr();
  },
  updateOcr() {
    const inputPdf = document.getElementById('from-format').value === 'pdf'
      || (document.getElementById('from-format').value === 'auto' && this.file?.isPdf);
    document.getElementById('pdf-images-row').hidden = !(this.enabled()
      && (document.getElementById('from-format').value === 'markdown'
       || (document.getElementById('from-format').value === 'auto' && !this.file?.isPdf))
      && document.getElementById('to-format').value === 'pdf');
    document.getElementById('pdf-recognition-row').hidden = !(this.enabled()
      && inputPdf
      && document.getElementById('to-format').value !== 'pdf');
  },
  async select(file) {
    const pending = { file, isPdf: /\.pdf$/i.test(file.name) || file.type === 'application/pdf', ready: false };
    this.file = pending;
    const prefix = await file.slice(0, 5).text();
    if (this.file !== pending) return null;
    pending.isPdf ||= prefix === '%PDF-';
    pending.ready = true;
    return pending;
  },
  async convert(from, to, input) {
    if (!this.enabled()) {
      throw new Error('PDF is unavailable in standalone or standard mode. Use cargo run --features pdf -- --serve.');
    }
    const size = input instanceof Blob ? input.size : new TextEncoder().encode(input).length;
    if (size > this.maxBytes) throw new Error('Maximum PDF conversion input: 16 MiB.');
    const headers = {
      'Content-Type': 'application/octet-stream',
      'X-Omnifile-Request': 'pdf',
      'X-Omnifile-From': from,
      'X-Omnifile-To': to
    };
    const ocr = document.getElementById('pdf-recognition-language');
    if (!document.getElementById('pdf-recognition-row').hidden && ocr.value.trim()) {
      headers['X-Omnifile-Ocr'] = ocr.value.trim();
    }
    let missing=0;
    if (from==='markdown' && to==='pdf') {
      const prepared=await omniPdfImages.prepare(input,headers);
      if(prepared.bundle)headers['X-Omnifile-Images']='bundle';
      input=prepared.input;
      missing=prepared.missing;
    }
    const response = await fetch('/api/pdf', { method: 'POST', headers, body: input });
    if (!response.ok) throw new Error(await response.text());
    if (to === 'pdf') {
      if (response.headers.get('Content-Type') !== 'application/pdf') throw new Error('No PDF was returned.');
      return { blob: await response.blob(), missing };
    }
    return { value: await response.text() };
  }
};
