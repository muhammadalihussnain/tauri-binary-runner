import { invoke } from '@tauri-apps/api/tauri';

const runBtn = document.getElementById('runBtn');
const output = document.getElementById('output');
const status = document.getElementById('status');
const platformSpan = document.getElementById('platform');

async function init() {
  try {
    const platform = await invoke('get_platform');
    platformSpan.textContent = platform;
  } catch (error) {
    platformSpan.textContent = 'Unknown';
    console.error('Failed to get platform:', error);
  }
}

async function runBinary() {
  runBtn.disabled = true;
  status.textContent = '⏳ Running...';
  status.className = 'status running';
  output.textContent = 'Executing binary...\n';

  try {
    const result = await invoke('run_binary');
    output.textContent = result;
    status.textContent = '✅ Success';
    status.className = 'status success';
  } catch (error) {
    output.textContent = `❌ Error: ${error}`;
    status.textContent = '❌ Failed';
    status.className = 'status error';
  } finally {
    runBtn.disabled = false;
  }
}

runBtn.addEventListener('click', runBinary);
init();
