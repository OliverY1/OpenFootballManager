import React from 'react';

interface AttributeRadarProps {
  technical: Record<string, number>;
  physical: Record<string, number>;
  mental: Record<string, number>;
  isGoalkeeper: boolean;
  accentColor?: string;
}

/** FM24-style 8-axis SVG attribute octagon radar chart. */
export const AttributeRadar: React.FC<AttributeRadarProps> = ({
  technical: t,
  physical: p,
  mental: m,
  isGoalkeeper,
  accentColor = '#28b073',
}) => {
  const axes = isGoalkeeper
    ? [
        { label: 'Reflexes', val: t.gk_reflexes ?? 10 },
        { label: 'Handling', val: t.gk_handling ?? 10 },
        { label: 'GK Pos', val: t.gk_positioning ?? 10 },
        { label: 'Aerial', val: ((p.jumping ?? 10) + (p.strength ?? 10)) / 2 },
        { label: 'Agility', val: p.agility ?? 10 },
        { label: 'Mental', val: ((m.concentration ?? 10) + (m.decisions ?? 10)) / 2 },
        { label: 'Distrib', val: ((t.passing ?? 10) + (t.first_touch ?? 10)) / 2 },
        { label: 'Composure', val: m.composure ?? 10 },
      ]
    : [
        { label: 'Attacking', val: ((t.finishing ?? 10) + (m.off_the_ball ?? 10)) / 2 },
        { label: 'Technical', val: ((t.first_touch ?? 10) + (t.dribbling ?? 10) + (t.technique ?? 10)) / 3 },
        { label: 'Vision', val: ((t.passing ?? 10) + (m.vision ?? 10) + (t.crossing ?? 10)) / 3 },
        { label: 'Mental', val: ((m.decisions ?? 10) + (m.composure ?? 10) + (m.anticipation ?? 10)) / 3 },
        { label: 'Defending', val: ((t.tackling ?? 10) + (m.positioning ?? 10) + (m.concentration ?? 10)) / 3 },
        { label: 'Aerial', val: ((t.heading ?? 10) + (p.jumping ?? 10)) / 2 },
        { label: 'Physical', val: ((p.strength ?? 10) + (p.stamina ?? 10) + (p.balance ?? 10)) / 3 },
        { label: 'Speed', val: ((p.pace ?? 10) + (p.acceleration ?? 10) + (p.agility ?? 10)) / 3 },
      ];

  const cx = 120;
  const cy = 115;
  const maxR = 76;
  const rings = [0.25, 0.5, 0.75, 1.0];

  const pointAt = (idx: number, frac: number) => {
    const ang = -Math.PI / 2 + (idx * Math.PI * 2) / axes.length;
    return {
      x: cx + Math.cos(ang) * maxR * frac,
      y: cy + Math.sin(ang) * maxR * frac,
    };
  };

  const polyPoints = axes
    .map((a, i) => {
      const pt = pointAt(i, Math.max(0.08, Math.min(1, a.val / 20)));
      return `${pt.x.toFixed(1)},${pt.y.toFixed(1)}`;
    })
    .join(' ');

  return (
    <svg viewBox="0 0 240 230" className="w-full max-w-[260px] mx-auto select-none">
      {rings.map((r) => {
        const pts = axes
          .map((_, i) => {
            const pt = pointAt(i, r);
            return `${pt.x.toFixed(1)},${pt.y.toFixed(1)}`;
          })
          .join(' ');
        return (
          <polygon
            key={r}
            points={pts}
            fill="none"
            stroke="rgba(255,255,255,0.12)"
            strokeWidth={r === 1 ? 1.2 : 0.8}
          />
        );
      })}
      {axes.map((a, i) => {
        const end = pointAt(i, 1);
        const lbl = pointAt(i, 1.24);
        return (
          <g key={a.label}>
            <line x1={cx} y1={cy} x2={end.x} y2={end.y} stroke="rgba(255,255,255,0.1)" strokeWidth="0.9" />
            <text
              x={lbl.x}
              y={lbl.y + 3}
              textAnchor="middle"
              fill="#9da4b0"
              fontSize="9"
              fontWeight="700"
            >
              {a.label}
            </text>
          </g>
        );
      })}
      <polygon points={polyPoints} fill={accentColor} fillOpacity="0.22" stroke={accentColor} strokeWidth="1.8" />
      {axes.map((a, i) => {
        const pt = pointAt(i, Math.max(0.08, Math.min(1, a.val / 20)));
        return <circle key={a.label} cx={pt.x} cy={pt.y} r="2.8" fill={accentColor} stroke="#0d0e11" strokeWidth="1.2" />;
      })}
    </svg>
  );
};
