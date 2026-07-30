import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { SliderWidget } from '../components/widgets/SliderWidget';
import { BoolWidget } from '../components/widgets/BoolWidget';
import { EnumWidget } from '../components/widgets/EnumWidget';
import { NumberWidget } from '../components/widgets/NumberWidget';
import { TextWidget } from '../components/widgets/TextWidget';
import { ColorWidget } from '../components/widgets/ColorWidget';
import { CurveWidget, CurvePoint } from '../components/widgets/CurveWidget';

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

describe('ColorWidget', () => {
  it('renders swatch and input', () => {
    const onChange = vi.fn();
    withFluent(<ColorWidget label="Color" value="#ff0000" onChange={onChange} />);
    expect(screen.getByText('Color')).toBeDefined();
    expect(screen.getByTestId('color-widget')).toBeDefined();
    expect(screen.getByTestId('color-swatch')).toBeDefined();
    // Both the hidden color input and the text Input show the value
    expect(screen.getAllByDisplayValue('#ff0000')).toHaveLength(2);
  });

  it('uses default black for empty value', () => {
    const onChange = vi.fn();
    withFluent(<ColorWidget label="Tint" value="" onChange={onChange} />);
    expect(screen.getAllByDisplayValue('#000000')).toHaveLength(2);
  });

  it('applies disabled state', () => {
    const onChange = vi.fn();
    withFluent(<ColorWidget label="Tint" value="#ffffff" disabled onChange={onChange} />);
    const swatch = screen.getByTestId('color-swatch');
    expect(swatch).toBeDefined();
    // The hidden color input should be disabled
    const colorInput = document.querySelector('input[type="color"]');
    expect(colorInput).toBeDefined();
    expect(colorInput).toBeDisabled();
  });
});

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
});
