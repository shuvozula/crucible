import React from 'react';

interface CrucibleLogoProps {
  size?: number;
  className?: string;
}

const CrucibleLogo: React.FC<CrucibleLogoProps> = ({ size = 180, className = '' }) => {
  const scale = size / 200;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 200 200"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
    >
      <defs>
        {/* Spotlight cone */}
        <linearGradient id="spotlight" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="#fbbf24" stopOpacity="0.35" />
          <stop offset="60%" stopColor="#fbbf24" stopOpacity="0.08" />
          <stop offset="100%" stopColor="#fbbf24" stopOpacity="0" />
        </linearGradient>

        {/* Bowl body gradient - left side (shadow) */}
        <linearGradient id="bowlBody" x1="0" y1="0" x2="1" y2="0">
          <stop offset="0%" stopColor="#1a1f36" />
          <stop offset="35%" stopColor="#2d3550" />
          <stop offset="65%" stopColor="#4a5570" />
          <stop offset="100%" stopColor="#64748b" />
        </linearGradient>

        {/* Bowl interior gradient */}
        <linearGradient id="bowlInside" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="#0f1424" />
          <stop offset="100%" stopColor="#1a1f36" />
        </linearGradient>

        {/* Rim highlight */}
        <linearGradient id="rim" x1="0" y1="0" x2="1" y2="0">
          <stop offset="0%" stopColor="#334155" />
          <stop offset="30%" stopColor="#94a3b8" />
          <stop offset="70%" stopColor="#cbd5e1" />
          <stop offset="100%" stopColor="#475569" />
        </linearGradient>

        {/* Molten glow - subtle heat light from within */}
        <radialGradient id="moltenGlow" cx="50%" cy="65%" r="40%">
          <stop offset="0%" stopColor="#fbbf24" stopOpacity="0.12" />
          <stop offset="40%" stopColor="#f59e0b" stopOpacity="0.04" />
          <stop offset="100%" stopColor="#f59e0b" stopOpacity="0" />
        </radialGradient>

        {/* Glow filter for light beam */}
        <filter id="lightGlow" x="-20%" y="-20%" width="140%" height="140%">
          <feGaussianBlur stdDeviation="4" result="blur" />
          <feMerge>
            <feMergeNode in="blur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>

        {/* Shadow under the bowl */}
        <filter id="bowlShadow" x="-10%" y="-5%" width="120%" height="130%">
          <feDropShadow dx="3" dy="2" stdDeviation="3" floodColor="#000" floodOpacity="0.4" />
        </filter>
      </defs>

      {/* Spotlight beam from above */}
      <polygon
        points="100,15 55,130 145,130"
        fill="url(#spotlight)"
        filter="url(#lightGlow)"
      />

      {/* Small light source at top */}
      <line x1="100" y1="8" x2="100" y2="18" stroke="#fbbf24" strokeWidth="2" opacity="0.6" />
      <circle cx="100" cy="8" r="3" fill="#fbbf24" opacity="0.5" />

      {/* Bowl shadow on ground */}
      <ellipse cx="105" cy="182" rx="55" ry="6" fill="rgba(0,0,0,0.15)" />

      {/* Bowl body */}
      <path
        d="M 55 115
           C 55 85, 75 72, 100 68
           C 125 72, 145 85, 145 115
           C 145 155, 125 175, 100 178
           C 75 175, 55 155, 55 115 Z"
        fill="url(#bowlBody)"
        stroke="#475569"
        strokeWidth="1"
        filter="url(#bowlShadow)"
      />

      {/* Bowl interior (opening) */}
      <ellipse
        cx="100" cy="115"
        rx="45" ry="12"
        fill="url(#bowlInside)"
        stroke="url(#rim)"
        strokeWidth="1.5"
      />

      {/* Inner rim highlight */}
      <ellipse
        cx="100" cy="114"
        rx="42" ry="10"
        fill="none"
        stroke="#94a3b8"
        strokeWidth="0.5"
        opacity="0.4"
      />

      {/* Molten glow inside bowl */}
      <ellipse
        cx="100" cy="170"
        rx="30" ry="10"
        fill="url(#moltenGlow)"
      />

      {/* Subtle side shadow - deeper shadow on left side of bowl */}
      <path
        d="M 55 115
           C 55 85, 75 72, 95 69
           L 95 178
           C 75 175, 55 155, 55 115 Z"
        fill="rgba(0, 0, 0, 0.12)"
      />

      {/* Rim specular highlight */}
      <path
        d="M 65 115
           C 65 88, 80 75, 100 70
           C 80 74, 68 86, 68 110
           C 68 112, 66 115, 65 115 Z"
        fill="rgba(148, 163, 184, 0.15)"
      />
    </svg>
  );
};

export default CrucibleLogo;
