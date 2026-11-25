import React from 'react';

interface CrucibleLogoProps {
  size?: number;
  className?: string;
}

const CrucibleLogo: React.FC<CrucibleLogoProps> = ({ size = 180, className = '' }) => (
  <img
    src="/crucible-logo.svg"
    alt="Crucible"
    width={size}
    height={size}
    className={className}
  />
);

export default CrucibleLogo;
