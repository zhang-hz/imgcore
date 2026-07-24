import type { ReactNode } from 'react';

export interface ParamSectionProps {
  label?: string;
  children?: ReactNode;
}

export function ParamSection({ label, children }: ParamSectionProps) {
  return (
    <div>
      {label && <div>{label}</div>}
      {children}
    </div>
  );
}
