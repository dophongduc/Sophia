/* Linux-only changes. This file does nothing on Windows.
   Loaded by index.html only when the app runs on Linux. */
(function(){
  if (!/Linux/i.test(navigator.userAgent) || /Android/i.test(navigator.userAgent)) return;

  // Online status: navigator.onLine can say "offline" under WebKitGTK when the internet works,
  // so check the connection for real.
  const pill = document.getElementById('networkStatus');
  async function reachable(){
    try {
      const ctrl = new AbortController();
      const t = setTimeout(() => ctrl.abort(), 4000);
      await fetch('https://www.cloudflare.com/cdn-cgi/trace', { mode: 'no-cors', cache: 'no-store', signal: ctrl.signal });
      clearTimeout(t);
      return true;
    } catch (e) { return false; }
  }
  async function check(){
    if (!pill) return;
    const online = navigator.onLine || await reachable();
    pill.textContent = online ? 'Online' : 'Offline';
    pill.classList.toggle('connected', online);
    pill.setAttribute('aria-label', online ? 'Online' : 'Offline');
  }
  if (pill) {
    window.addEventListener('online', check);
    window.addEventListener('offline', check);
    check();
    setInterval(check, 30000);
  }

  // Low-power mode on Linux, the first time only. The user can change it in Settings.
  const saved = JSON.parse(localStorage.getItem('stellar-settings') || '{}');
  if (saved.lowPowerMode === undefined && typeof applyLowPowerMode === 'function') {
    applyLowPowerMode(true);
    localStorage.setItem('stellar-settings', JSON.stringify({ ...saved, lowPowerMode: true }));
    const box = document.getElementById('lowPowerMode');
    if (box) box.checked = true;
  }
})();