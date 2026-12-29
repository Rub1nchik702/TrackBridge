import React from 'react';

interface ToggleSwitchProps {
  checked: boolean;
  disabled?: boolean;
  onChange: (next: boolean) => void;
  ariaLabel: string;
}

export const ToggleSwitch: React.FC<ToggleSwitchProps> = ({
  checked,
  disabled = false,
  onChange,
  ariaLabel,
}) => {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={ariaLabel}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={[
        'relative inline-flex h-[22px] w-[38px] shrink-0 items-center rounded-full border p-0',
        'transition-[background-color,border-color] duration-150 ease-ui-out',
        'focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent',
        disabled ? 'cursor-not-allowed opacity-45' : 'cursor-pointer',
        checked
          ? 'border-accent bg-accent'
          : 'border-[rgba(246,243,238,0.16)] bg-[rgba(246,243,238,0.08)]',
      ].join(' ')}
    >
      <span
        className={[
          'pointer-events-none block h-4 w-4 rounded-full',
          'transition-[transform,background-color] duration-150 ease-ui-out motion-reduce:transition-none',
          checked
            ? 'translate-x-[18px] bg-on-accent'
            : 'translate-x-[2px] bg-[#D4D4D8]',
        ].join(' ')}
      />
    </button>
  );
};
