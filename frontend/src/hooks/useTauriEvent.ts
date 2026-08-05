import { useEffect, useRef } from 'react';
import { registerEventStores, setupEventListeners, teardownEventListeners, type StoreActions } from '../api/events';

/**
 * App 级 app_event 监听接线（F01：此前死 hooks 零调用点，App.tsx 内联重复
 * 实现 setup/teardown——现统一接线本 hook，App 不再各自维护）。
 *
 * refs 经 ref 保存最新值：回调对象每次渲染重建不影响订阅生命周期（effect
 * 依赖为空数组）；events.ts 的 pending 守卫保证 StrictMode 双挂载下
 * 只注册一份监听（无双重订阅竞态）。
 */
export function useAppEvents(refs: StoreActions) {
  const refsRef = useRef(refs);
  refsRef.current = refs;

  useEffect(() => {
    registerEventStores(refsRef.current);
    setupEventListeners();
    return () => {
      teardownEventListeners();
    };
  }, []);
}
