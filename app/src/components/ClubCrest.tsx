import React, { useId } from 'react';

interface ClubCrestProps {
  clubId: string;
  shortName: string;
  primary: string;
  secondary: string;
  size?: number;
}

function hashStr(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return Math.abs(h);
}

/** Procedural vector football club crest with distinct kit patterns per club. */
export const ClubCrest: React.FC<ClubCrestProps> = ({
  clubId,
  shortName,
  primary,
  secondary,
  size = 40,
}) => {
  const uid = useId();
  const clipId = `crest-clip-${uid}`;
  const pattern = hashStr(clubId) % 5;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      className="shrink-0 drop-shadow-[0_2px_6px_rgba(0,0,0,0.5)]"
      aria-hidden="true"
    >
      <defs>
        <clipPath id={clipId}>
          <path d="M10 8 L54 8 L54 32 C54 47 32 58 32 58 C32 58 10 47 10 32 Z" />
        </clipPath>
      </defs>

      <g clipPath={`url(#${clipId})`}>
        <rect x="0" y="0" width="64" height="64" fill={primary} />
        {pattern === 0 && (
          <>
            <rect x="19" y="0" width="8" height="64" fill={secondary} opacity="0.88" />
            <rect x="37" y="0" width="8" height="64" fill={secondary} opacity="0.88" />
          </>
        )}
        {pattern === 1 && (
          <polygon points="0,48 48,0 64,0 64,16 16,64 0,64" fill={secondary} opacity="0.88" />
        )}
        {pattern === 2 && (
          <>
            <rect x="0" y="18" width="64" height="10" fill={secondary} opacity="0.88" />
            <rect x="0" y="38" width="64" height="10" fill={secondary} opacity="0.88" />
          </>
        )}
        {pattern === 3 && (
          <>
            <rect x="32" y="0" width="32" height="32" fill={secondary} opacity="0.88" />
            <rect x="0" y="32" width="32" height="32" fill={secondary} opacity="0.88" />
          </>
        )}
        {pattern === 4 && (
          <polygon points="10,22 32,36 54,22 54,32 32,46 10,32" fill={secondary} opacity="0.9" />
        )}
        <rect x="10" y="22" width="44" height="17" fill="#0d0e11" opacity="0.82" />
      </g>

      <path
        d="M10 8 L54 8 L54 32 C54 47 32 58 32 58 C32 58 10 47 10 32 Z"
        fill="none"
        stroke={secondary}
        strokeWidth="2.8"
      />
      <text
        x="32"
        y="34.5"
        textAnchor="middle"
        fill="#f8fafc"
        fontSize="12.5"
        fontWeight="800"
        fontFamily="'Nimbus Sans Narrow', 'Arial Narrow', sans-serif"
        letterSpacing="0.08em"
      >
        {shortName.slice(0, 3)}
      </text>
    </svg>
  );
};
