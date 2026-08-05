import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/react';
import { ExifView } from '../../components/info/ExifView';
import type { ExifSummary } from '../../types/image';

const FULL_EXIF: ExifSummary = {
  camera_make: 'Canon',
  camera_model: 'EOS R5',
  lens: 'RF50mm F1.8 STM',
  focal_length: '50mm',
  aperture: 'f/2.8',
  shutter_speed: '1/125s',
  iso: 640,
  date_taken: 1705314600, // 2024-01-15 10:30:00 UTC
};

describe('ExifView', () => {
  it('显示真实 EXIF 字段、图片尺寸/格式/大小与 GPS 坐标', () => {
    const { getByText } = render(
      <ExifView
        exif={FULL_EXIF}
        imageInfo={{ width: 4000, height: 3000, format: 'JPEG', bit_depth: 8, color_space: 'sRGB' }}
        gps={{ latitude: 48.85806, longitude: -73.96667, altitude: 123.4 }}
        size={2_412_345}
      />,
    );
    // 相机/镜头/曝光
    expect(getByText('Canon EOS R5')).toBeTruthy();
    expect(getByText('RF50mm F1.8 STM')).toBeTruthy();
    expect(getByText('50mm')).toBeTruthy();
    expect(getByText('f/2.8')).toBeTruthy();
    expect(getByText('1/125s')).toBeTruthy();
    expect(getByText('640')).toBeTruthy();
    // 尺寸/格式/大小（F14：真实数据展示，不再是空面板）
    expect(getByText('4000×3000 px')).toBeTruthy();
    expect(getByText('JPEG')).toBeTruthy();
    expect(getByText('2.30 MB')).toBeTruthy();
    // GPS（F33：真实坐标）
    expect(getByText('48.85806° N, 73.96667° W')).toBeTruthy();
    expect(getByText('123.4 m')).toBeTruthy();
  });

  it('缺失字段（无 EXIF/GPS/图片信息）不渲染空行', () => {
    const { queryByText, getByText } = render(
      <ExifView exif={{}} imageInfo={null} gps={null} size={0} />,
    );
    // 只有标题渲染，无任何值行
    expect(getByText('Camera')).toBeTruthy();
    expect(queryByText('Coordinates')).toBeNull();
    expect(queryByText('Dimensions')).toBeNull();
  });
});
