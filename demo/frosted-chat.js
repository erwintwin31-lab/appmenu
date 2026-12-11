/* Appmenu: extended, simulated AI chat (demo only) */
(() => {
  const MAIN = document.getElementById('main');
  const WIN = document.querySelector('.win');
  if (!MAIN || !WIN) return;

  const dx = key => (window.appmenuDemoText ? window.appmenuDemoText(key) : key);
  const attr = key => dx(key).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  let lastQuestion = '';
  let chat = null;

  const isAiOverview = (node) => {
    if (!(node instanceof HTMLElement)) return false;
    return node.classList.contains('ai') || node.classList.contains('ai-overview');
  };

  const addMoreButton = (container) => {
    if (container.querySelector('.frost-more')) return;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'frost-more';
    button.textContent = dx('chat.more');
    button.addEventListener('click', () => openChat());
    container.appendChild(button);
  };

  const scanForOverview = () => {
    MAIN.querySelectorAll('.ai, .ai-overview').forEach((node) => {
      // Not inside the simulated terminal: its AI lines also use the class "ai".
      if (node.closest('.cli-term')) return;
      if (!node.querySelector('.frost-more')) addMoreButton(node);
    });
  };

  const buildChat = () => {
    if (chat) return chat;
    chat = document.createElement('section');
    chat.className = 'frost-chat';
    chat.setAttribute('aria-label', dx('chat.label'));
    chat.innerHTML = `
      <div class="frost-chat-top">
        <button class="frost-nav" data-action="back" title="${attr('chat.back')}" aria-label="${attr('chat.back')}">←</button>
        <button class="frost-nav" data-action="forward" title="${attr('chat.forward')}" aria-label="${attr('chat.forward')}" disabled>→</button>
        <div class="frost-chat-logo">appmenu</div>
      </div>
      <div class="frost-chat-log" aria-live="polite"></div>
      <form class="frost-chat-form">
        <input class="frost-chat-input" type="text" placeholder="${attr('chat.placeholder')}" aria-label="${attr('chat.input')}" />
        <button class="frost-chat-send" type="submit">${attr('chat.send')}</button>
      </form>
      <p class="frost-chat-note">${attr('chat.note')}</p>
    `;

    const log = chat.querySelector('.frost-chat-log');
    const form = chat.querySelector('.frost-chat-form');
    const input = chat.querySelector('.frost-chat-input');
    const back = chat.querySelector('[data-action="back"]');
    const forward = chat.querySelector('[data-action="forward"]');

    const message = (text, kind = 'ai') => {
      const item = document.createElement('div');
      item.className = `frost-msg ${kind}`;
      item.textContent = text;
      log.appendChild(item);
      log.scrollTop = log.scrollHeight;
    };

    back.addEventListener('click', () => {
      chat.classList.remove('open');
      document.body.classList.remove('frost-chat-open');
      forward.disabled = false;
    });

    forward.addEventListener('click', () => openChat());

    form.addEventListener('submit', (event) => {
      event.preventDefault();
      const value = input.value.trim();
      if (!value) return;
      message(value, 'user');
      input.value = '';
      setTimeout(() => message(dx('chat.reply')), 350);
    });

    WIN.appendChild(chat);
    return chat;
  };

  const openChat = () => {
    const panel = buildChat();
    const log = panel.querySelector('.frost-chat-log');
    if (!log.children.length && lastQuestion) {
      const intro = document.createElement('div');
      intro.className = 'frost-msg user';
      intro.textContent = lastQuestion;
      log.appendChild(intro);
      const answer = document.createElement('div');
      answer.className = 'frost-msg';
      answer.textContent = dx('chat.intro');
      log.appendChild(answer);
    }
    panel.classList.add('open');
    document.body.classList.add('frost-chat-open');
    panel.querySelector('.frost-chat-input').focus();
  };

  const captureQuestion = () => {
    const field = document.querySelector('#qi, #q, input[type="search"], input[name="q"]');
    if (field && field.value.trim()) lastQuestion = field.value.trim();
  };

  const observer = new MutationObserver(scanForOverview);
  observer.observe(MAIN, { childList: true, subtree: true });
  document.addEventListener('input', captureQuestion, true);
  document.addEventListener('submit', captureQuestion, true);
  // A language change rebuilds the closed chat and the "learn more" buttons.
  window.AppmenuI18n?.subscribe?.(() => {
    MAIN.querySelectorAll('.frost-more').forEach((b) => { b.textContent = dx('chat.more'); });
    if (chat && !chat.classList.contains('open')) { chat.remove(); chat = null; }
  });
  scanForOverview();
})();
