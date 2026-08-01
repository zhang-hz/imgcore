// frontend/e2e/sequences/presets.ts — 可复用步骤预设 + fixture 文件名表
import type { Step } from './composer';
import { importFiles } from '../actions/files';
import { addNode, executePipeline, setParam } from '../actions/pipeline';
import { sendToBatch, waitForBatchDone } from '../actions/batch';

/** manifest.json 中 4 个真实 fixture 的文件名（runRandomSequence 的本地映射表） */
export const FIXTURE_NAMES = [
  'gradient-1920x1080.png',
  'gradient-1920x1080.jpg',
  'gradient-1920x1080.tiff',
  'gradient-1920x1080.webp',
] as const;

/** 导入指定 fixture 文件的步骤 */
export function importStep(names: string[]): Step {
  return { name: `import(${names.length})`, run: (page) => importFiles(page, names) };
}

/** 逐个添加算子的步骤序列 */
export function addNodesStep(opIds: string[]): Step[] {
  return opIds.map((opId) => ({ name: `add-${opId}`, run: (page) => addNode(page, opId) }));
}

/** 执行管道的步骤 */
export function executeStep(timeoutMs = 20_000): Step {
  return { name: 'execute', timeoutMs, run: (page) => executePipeline(page) };
}

/** 设置当前选中节点参数的步骤（参数面板单例） */
export function setParamStep(key: string, value: number): Step {
  return { name: `param-${key}=${value}`, run: (page) => setParam(page, key, value) };
}

/** 发送并等待批处理完成（N 项；真实链路：send-to-batch 即自动启动） */
export function batchRunStep(count: number): Step {
  return {
    name: `batch-run(${count})`,
    timeoutMs: 60_000,
    run: async (page) => {
      await sendToBatch(page, count);
      await waitForBatchDone(page, count);
    },
  };
}

/** 常用管道预设：Exposure → White Balance → Tone Curve */
export function presetPipelineSteps(): Step[] {
  return [
    ...addNodesStep(['exposure', 'white-balance', 'tone-curve']),
    executeStep(),
  ];
}
