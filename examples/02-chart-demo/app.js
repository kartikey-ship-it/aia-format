document.addEventListener('DOMContentLoaded', () => {
    const canvas = document.getElementById('chart');
    const ctx = canvas.getContext('2d');

    // Handle HiDPI displays
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    canvas.width = rect.width * dpr;
    canvas.height = rect.height * dpr;
    ctx.scale(dpr, dpr);

    const width = rect.width;
    const height = rect.height;
    const padding = { top: 40, right: 30, bottom: 50, left: 60 };
    const chartW = width - padding.left - padding.right;
    const chartH = height - padding.top - padding.bottom;

    const data = [
        { label: 'Q1', value: 42000, color: '#4f81bd' },
        { label: 'Q2', value: 58000, color: '#9cbb58' },
        { label: 'Q3', value: 49000, color: '#f79646' },
        { label: 'Q4', value: 72000, color: '#c5504b' },
    ];

    const maxValue = 80000;
    const barCount = data.length;
    const barGap = chartW / barCount;
    const barWidth = barGap * 0.55;

    // Draw axes
    ctx.strokeStyle = '#ccc';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(padding.left, padding.top);
    ctx.lineTo(padding.left, height - padding.bottom);
    ctx.lineTo(width - padding.right, height - padding.bottom);
    ctx.stroke();

    // Draw Y-axis gridlines and labels
    ctx.fillStyle = '#666';
    ctx.font = '12px system-ui, sans-serif';
    ctx.textAlign = 'right';
    ctx.textBaseline = 'middle';
    const steps = 5;
    for (let i = 0; i <= steps; i++) {
        const y = padding.top + (chartH * i / steps);
        const val = maxValue - (maxValue * i / steps);
        ctx.fillText('$' + (val / 1000).toFixed(0) + 'k', padding.left - 10, y);
        if (i > 0) {
            ctx.strokeStyle = '#eee';
            ctx.beginPath();
            ctx.moveTo(padding.left, y);
            ctx.lineTo(width - padding.right, y);
            ctx.stroke();
        }
    }

    // Draw bars
    data.forEach((d, i) => {
        const x = padding.left + barGap * i + (barGap - barWidth) / 2;
        const barH = (d.value / maxValue) * chartH;
        const y = padding.top + (chartH - barH);

        // Bar shadow
        ctx.fillStyle = 'rgba(0,0,0,0.05)';
        ctx.fillRect(x + 3, y + 3, barWidth, barH);

        // Bar
        ctx.fillStyle = d.color;
        ctx.fillRect(x, y, barWidth, barH);

        // Value label on top
        ctx.fillStyle = '#333';
        ctx.font = 'bold 13px system-ui, sans-serif';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'bottom';
        ctx.fillText('$' + (d.value / 1000).toFixed(0) + 'k', x + barWidth / 2, y - 6);

        // X-axis label
        ctx.fillStyle = '#555';
        ctx.font = '13px system-ui, sans-serif';
        ctx.textBaseline = 'top';
        ctx.fillText(d.label, x + barWidth / 2, height - padding.bottom + 10);
    });
});
