export interface ControlPanelProps {
  nodeId: string;
  params: Record<string, unknown>;
  opId: string;
  onParamChange: (key: string, value: unknown) => void;
}

export function ControlPanel({ nodeId, params, opId, onParamChange: _onParamChange }: ControlPanelProps) {
  return <div>ControlPanel (node: {nodeId}, op: {opId}, params: {Object.keys(params).length})</div>;
}
