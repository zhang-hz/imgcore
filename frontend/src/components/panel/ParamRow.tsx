import type { ReactNode } from 'react';

export interface ParamRowProps {
  label?: string;
  children?: ReactNode;
}

export function ParamRow({ label, children }: ParamRowProps) {
  return (
    <div>
      {label && <div>{label}</div>}
      {children}
    </div>
  );
}
