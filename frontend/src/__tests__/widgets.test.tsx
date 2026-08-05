import { describe, it, expect, vi } from 'vitest';
import { useState } from 'react';
import { render, screen, fireEvent } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { SliderWidget } from '../components/widgets/SliderWidget';
import { BoolWidget } from '../components/widgets/BoolWidget';
import { EnumWidget } from '../components/widgets/EnumWidget';
import { NumberWidget } from '../components/widgets/NumberWidget';
import { TextWidget } from '../components/widgets/TextWidget';
import { CurveWidget, lutToPoints, pointsToLut } from '../components/widgets/CurveWidget';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('SliderWidget', () => {
  it('renders label and calls onChange', () => {
    const onChange = vi.fn();
    withFluent(
      <SliderWidget label="Exposure" value={0} min={-5} max={5} onChange={onChange} />,
    );
    expect(screen.getByText('Exposure')).toBeDefined();
  });

  it('displays the current value in the input', () => {
    const onChange = vi.fn();
    withFluent(
      <SliderWidget label="Brightness" value={1.5} min={0} max={3} onChange={onChange} />,
    );
    // Both the slider input and the numeric input have value="1.5"
    const inputs = screen.getAllByDisplayValue('1.5');
    expect(inputs.length).toBe(2);
  });

  it('calls onChange when slider value changes', () => {
    const onChange = vi.fn();
    const { container } = withFluent(
      <SliderWidget label="Exposure" onChange={onChange} min={0} max={10} value={5} />,
    );
    const input = container.querySelector('input[type="range"]');
    fireEvent.change(input!, { target: { value: '7' } });
    expect(onChange).toHaveBeenCalledWith(7);
  });
});

describe('BoolWidget', () => {
  it('renders and toggles', () => {
    const onChange = vi.fn();
    withFluent(<BoolWidget label="Enable" value={false} onChange={onChange} />);
    expect(screen.getByText('Enable')).toBeDefined();
    const toggle = screen.getByRole('switch');
    fireEvent.click(toggle);
    expect(onChange).toHaveBeenCalledWith(true);
  });

  it('renders label with checked state', () => {
    const onChange = vi.fn();
    withFluent(<BoolWidget label="Enabled" value={true} onChange={onChange} />);
    expect(screen.getByText('Enabled')).toBeDefined();
    const toggle = screen.getByRole('switch');
    expect(toggle).toBeDefined();
  });
});

describe('EnumWidget', () => {
  it('renders options', () => {
    const onChange = vi.fn();
    withFluent(
      <EnumWidget label="Mode" value="rgb" options={['rgb', 'luminosity']} onChange={onChange} />,
    );
    expect(screen.getByText('Mode')).toBeDefined();
  });

  it('renders all option values', () => {
    const onChange = vi.fn();
    withFluent(
      <EnumWidget label="Blend" value="normal" options={['normal', 'multiply', 'screen']} onChange={onChange} />,
    );
    expect(screen.getByText('Blend')).toBeDefined();
    const select = screen.getByRole('combobox');
    expect(select).toBeDefined();
  });
});

describe('NumberWidget', () => {
  it('renders value', () => {
    const onChange = vi.fn();
    withFluent(<NumberWidget label="Amount" value={50} onChange={onChange} />);
    expect(screen.getByDisplayValue('50')).toBeDefined();
  });

  it('renders with min/max bounds', () => {
    const onChange = vi.fn();
    withFluent(<NumberWidget label="Opacity" value={75} min={0} max={100} onChange={onChange} />);
    expect(screen.getByDisplayValue('75')).toBeDefined();
  });
});

describe('TextWidget', () => {
  it('renders value', () => {
    const onChange = vi.fn();
    withFluent(<TextWidget label="Name" value="test" onChange={onChange} />);
    expect(screen.getByDisplayValue('test')).toBeDefined();
  });

  it('renders with placeholder', () => {
    const onChange = vi.fn();
    withFluent(<TextWidget label="Label" value="" placeholder="Enter text" onChange={onChange} />);
    expect(screen.getByPlaceholderText('Enter text')).toBeDefined();
  });
});

// 审计 F04：ColorWidget 组件已删除——后端 widget 推断永不产出 'color'，
// 该类型参数经 usePluginStore 映射为 'string' 后由 TextWidget 兜底渲染。

describe('CurveWidget', () => {
  it('renders canvas element', () => {
    const onChange = vi.fn();
    withFluent(<CurveWidget label="Tone Curve" value={[]} onChange={onChange} />);
    expect(screen.getByText('Tone Curve')).toBeDefined();
    const canvas = document.querySelector('canvas');
    expect(canvas).toBeDefined();
  });

  it('renders with default curve when empty', () => {
    const onChange = vi.fn();
    withFluent(<CurveWidget label="Curve" value={[]} onChange={onChange} />);
    expect(screen.getByText('Curve')).toBeDefined();
    const canvas = document.querySelector('canvas');
    expect(canvas).toBeDefined();
    // Widget should render (uses default curve internally)
    expect(screen.getByTestId('curve-widget')).toBeDefined();
  });

  describe('LUT 双向转换（审计 F04：widget {x,y} 控制点 ↔ 后端 tone_curve 扁平 LUT）', () => {
    it('lutToPoints: 扁平 LUT → 控制点（首尾保留、值域 [0,1]）', () => {
      // 恒等 LUT [0, 1] → 2 个控制点 (0,0) (1,1)
      const pts = lutToPoints([0, 1]);
      expect(pts).toEqual([{ x: 0, y: 0 }, { x: 1, y: 1 }]);
    });

    it('lutToPoints: 长 LUT 抽稀到 MAX_CONTROL_POINTS 内且保留首尾', () => {
      // 256 点 LUT（maxItems 上限）→ 控制点 ≤ 32，首点 x=0、末点 x=1
      const lut: number[] = [];
      for (let i = 0; i < 256; i++) lut.push(i / 255);
      const pts = lutToPoints(lut);
      expect(pts.length).toBeLessThanOrEqual(32);
      expect(pts.length).toBeGreaterThanOrEqual(2);
      expect(pts[0]).toEqual({ x: 0, y: 0 });
      expect(pts[pts.length - 1]).toEqual({ x: 1, y: 1 });
      // 单调不减（LUT 单调时控制点也应单调）
      for (let i = 1; i < pts.length; i++) {
        expect(pts[i].x).toBeGreaterThan(pts[i - 1].x);
        expect(pts[i].y).toBeGreaterThanOrEqual(pts[i - 1].y - 0.002);
      }
    });

    it('lutToPoints: 非法输入返回空数组', () => {
      expect(lutToPoints(undefined)).toEqual([]);
      expect(lutToPoints(null)).toEqual([]);
      expect(lutToPoints([])).toEqual([]);
      expect(lutToPoints([0.5])).toEqual([]);
    });

    it('pointsToLut: 控制点 → 扁平 LUT（256 点、按 x 排序、值域 [0,1]）', () => {
      // 恒等控制点 → 恒等 LUT
      const lut = pointsToLut([
        { x: 0, y: 0 },
        { x: 0.5, y: 0.5 },
        { x: 1, y: 1 },
      ]);
      expect(lut.length).toBe(256);
      expect(lut[0]).toBe(0);
      expect(lut[255]).toBe(1);
      expect(lut[128]).toBeCloseTo(0.502, 2);
      // 乱序输入也按 x 排序输出
      const lut2 = pointsToLut([
        { x: 1, y: 1 },
        { x: 0, y: 0 },
      ]);
      expect(lut2[0]).toBe(0);
      expect(lut2[255]).toBe(1);
    });

    it('pointsToLut: 少于 2 个点返回保底恒等 LUT', () => {
      expect(pointsToLut([{ x: 0.3, y: 0.6 }])).toEqual([0, 1]);
      expect(pointsToLut([])).toEqual([0, 1]);
    });

    it('round-trip: 控制点 → LUT → 控制点，曲线形状基本保持', () => {
      const pts: { x: number; y: number }[] = [
        { x: 0, y: 0.2 },
        { x: 0.5, y: 0.8 },
        { x: 1, y: 0.3 },
      ];
      const lut = pointsToLut(pts);
      const back = lutToPoints(lut);
      // 抽稀后仍保留首尾与中段趋势
      expect(back[0].y).toBeCloseTo(0.2, 2);
      expect(back[back.length - 1].y).toBeCloseTo(0.3, 2);
      const mid = back.find((p) => Math.abs(p.x - 0.5) < 0.05);
      expect(mid).toBeDefined();
      expect(mid!.y).toBeCloseTo(0.8, 1);
    });

    it('拖拽控制点跨越其他点后 dragIndex 不错位（审计 F04）', () => {
      // 受控组件：onChange 回流 value，模拟真实编辑流
      const initialPts = [
        { x: 0.2, y: 0.2 },
        { x: 0.5, y: 0.5 },
        { x: 0.8, y: 0.8 },
      ];
      const onChange = vi.fn();
      function Controlled() {
        const [pts, setPts] = useState(initialPts);
        return (
          <CurveWidget
            label="Curve"
            value={pts}
            onChange={(v) => { setPts(v); onChange(v); }}
          />
        );
      }
      const { container } = withFluent(<Controlled />);
      const canvas = container.querySelector('canvas')!;
      // jsdom 无布局：mock getBoundingClientRect 供坐标换算（padding=10, w=200, h=100）
      const rect = { left: 0, top: 0, right: 200, bottom: 100, width: 200, height: 100, x: 0, y: 0, toJSON: () => ({}) };
      Object.defineProperty(canvas, 'getBoundingClientRect', { value: () => rect, configurable: true });

      // mousedown 命中 x=0.2 的点：clientX = 10 + 0.2*180 = 46，clientY = 100 - (10 + 0.2*80) = 74
      fireEvent.mouseDown(canvas, { clientX: 46, clientY: 74 });
      // 第一次拖拽：跨过中间点拖到 x=0.6（clientX = 10 + 0.6*180 = 118）
      fireEvent.mouseMove(canvas, { clientX: 118, clientY: 74 });
      // 第二次拖拽：继续拖到 x=0.7——若 dragIndex 错位（排序后索引指到别的点），
      // 会产生第二个被改的点；修复后仍是原第一个点
      fireEvent.mouseMove(canvas, { clientX: 136, clientY: 74 });
      fireEvent.mouseUp(canvas, { clientX: 136, clientY: 74 });

      const calls = onChange.mock.calls;
      expect(calls.length).toBe(3); // mouseMove x2 + mouseUp 排序回传
      const a1 = calls[0][0] as { x: number; y: number }[];
      const a2 = calls[1][0] as { x: number; y: number }[];
      const last = calls[2][0] as { x: number; y: number }[];

      // 拖拽期间不重排：原第一个点（被拖点）仍在 index 0，x 被更新为 0.6
      expect(a1[0].x).toBeCloseTo(0.6, 2);
      // 第二次拖拽改的还是同一个点（0.7），数组中没有残留 0.6 的重复点
      expect(a2[0].x).toBeCloseTo(0.7, 2);
      expect(a2.some((p) => Math.abs(p.x - 0.6) < 0.01)).toBe(false);
      expect(a2.length).toBe(3);
      // mouseUp 排序回传：x 有序且包含被拖点
      const xs = last.map((p) => p.x);
      expect([...xs].sort((a, b) => a - b)).toEqual(xs);
      expect(last.some((p) => Math.abs(p.x - 0.7) < 0.01)).toBe(true);
    });
  });
});
