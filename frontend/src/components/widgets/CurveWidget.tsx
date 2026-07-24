import type { FunctionComponent } from 'react';

export interface CurveWidgetProps {
  label: string;
  value: number[];
  disabled?: boolean;
  onChange: (value: number[]) => void;
}

export const CurveWidget: FunctionComponent<CurveWidgetProps> = () => {
  return <div>CurveWidget</div>;
};
