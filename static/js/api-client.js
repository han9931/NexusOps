/**
 * API Client — wraps fetch with auto JSON handling and error formatting.
 */
const ApiClient = {
  BASE: '/api',

  async request(method, path, body) {
    const opts = {
      method,
      headers: { 'Content-Type': 'application/json' },
    };
    if (body) opts.body = JSON.stringify(body);

    const res = await fetch(this.BASE + path, opts);

    if (res.status === 401) {
      window.location.href = '/';
      throw new Error('Unauthorized');
    }

    const json = await res.json();
    if (!res.ok || json.code !== 0) {
      const msg = (json && json.message) || `Request failed (${res.status})`;
      throw new Error(msg);
    }
    return json;
  },

  get(path)     { return this.request('GET', path); },
  post(path, b) { return this.request('POST', path, b); },
  put(path, b)  { return this.request('PUT', path, b); },
  delete(path)  { return this.request('DELETE', path); },
};
