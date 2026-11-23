import { useEffect, useState } from 'react';
import './App.css';

function App() {
  const [systemInfo, setSystemInfo] = useState({
    cpu_usage: 0,
    ram_total: 0,
    ram_used: 0,
    ram_usage: 0,
  });
  const [status, setStatus] = useState('Verbinde...');

  useEffect(() => {
    let ws;
    let reconnectTimer;
    let isMounted = true;

    const connect = () => {
      ws = new WebSocket('ws://127.0.0.1:3000/ws');

      ws.onopen = () => {
        if (isMounted) setStatus('Verbunden (Live)');
      };

      ws.onmessage = (event) => {
        if (isMounted) {
          const data = JSON.parse(event.data);
          setSystemInfo(data);
        }
      };

      ws.onerror = () => {
        if (isMounted) setStatus('Verbindungsfehler');
      };

      ws.onclose = () => {
        if (isMounted) {
          setStatus('Getrennt – verbinde neu...');
          reconnectTimer = setTimeout(connect, 2000);
        }
      };
    };

    connect();

    return () => {
      isMounted = false;
      clearTimeout(reconnectTimer);
      if (ws) ws.close();
    };
  }, []);

  const formatGB = (bytes) => (bytes / 1024 ** 3).toFixed(2);

  return (
    <div style={{ maxWidth: '600px', margin: '40px auto', fontFamily: 'sans-serif' }}>
      <h1>System Monitor</h1>
      <p>
        Status: <strong>{status}</strong>
      </p>

      <div style={{ display: 'grid', gap: '20px', marginTop: '30px' }}>
        <div style={{ padding: '20px', border: '1px solid #444', borderRadius: '8px' }}>
          <h2>CPU Auslastung</h2>
          <p style={{ fontSize: '2rem', margin: '10px 0' }}>
            {systemInfo.cpu_usage.toFixed(1)} %
          </p>
          <progress
            value={systemInfo.cpu_usage}
            max="100"
            style={{ width: '100%', height: '20px' }}
          />
        </div>

        <div style={{ padding: '20px', border: '1px solid #444', borderRadius: '8px' }}>
          <h2>RAM Auslastung</h2>
          <p style={{ fontSize: '2rem', margin: '10px 0' }}>
            {systemInfo.ram_usage.toFixed(1)} %
          </p>
          <p style={{ color: '#aaa' }}>
            {formatGB(systemInfo.ram_used)} GB / {formatGB(systemInfo.ram_total)} GB
          </p>
          <progress
            value={systemInfo.ram_usage}
            max="100"
            style={{ width: '100%', height: '20px' }}
          />
        </div>
      </div>
    </div>
  );
}

export default App;