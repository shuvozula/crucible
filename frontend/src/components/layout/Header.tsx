import React, { useState } from 'react';
import './Header.css';
import { moduleNavigator } from '../../services/api';

const Header: React.FC = () => {
  const [aiQuery, setAiQuery] = useState('');
  const [isFocused, setIsFocused] = useState(false);

  const handleLogoClick = () => {
    moduleNavigator.navigate('home');
  };

  const handleAISubmit = () => {
    if (aiQuery.trim()) {
      console.log('AI query:', aiQuery);
      setAiQuery('');
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
      e.preventDefault();
      (document.querySelector('.header__input') as HTMLInputElement)?.focus();
    }
  };

  return (
    <header className="header" onKeyDown={handleKeyDown}>
      {/* Left: Logo */}
      <div className="header__left">
        <div className="header__logo" onClick={handleLogoClick}>
          <svg width="32" height="32" viewBox="0 0 40 40" fill="none" xmlns="http://www.w3.org/2000/svg">
            <rect width="40" height="40" rx="8" fill="#3B82F6"/>
            <path d="M10 12H16V28H10V12ZM13 15V25H13.5V15H13ZM18 12H24C26.2 12 28 13.8 28 16V17C28 19.2 26.2 21 24 21H18V12ZM21 15V18H23.5C24.3 18 25 17.3 25 16.5V16.5C25 15.7 24.3 15 23.5 15H21V15ZM18 24V21H21V24H18Z" fill="white"/>
          </svg>
          <span className="header__title">Crucible</span>
        </div>
      </div>

      {/* Center: AI Search */}
      <div className="header__center">
        <div className="header__search">
          <svg className="header__search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/>
          </svg>
          <input
            type="text"
            placeholder='Ask AI — e.g., "Show me all work orders for this week"'
            value={aiQuery}
            onChange={(e) => setAiQuery(e.target.value)}
            onFocus={() => setIsFocused(true)}
            onBlur={() => setIsFocused(false)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') handleAISubmit();
            }}
            className={`header__input${isFocused ? ' header__input--focused' : ''}`}
          />
          <span className="header__shortcut">⌘K</span>
        </div>
      </div>

      {/* Right: User Avatar (hidden) */}
      <div className="header__right" />
    </header>
  );
};

export default Header;
