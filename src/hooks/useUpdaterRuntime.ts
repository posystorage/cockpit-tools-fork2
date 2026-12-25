import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { UpdateRuntimeInfo } from '../types/updater';
import { sanitizeUpdaterErrorMessage } from '../utils/updaterRetry';

export function useUpdaterRuntime(writeUpdateLog: (level: 'warn', message: string) => void) {
  const [updateRuntimeInfo, setUpdateRuntimeInfo] = useState<UpdateRuntimeInfo | null>(null);
  const [updateRuntimeInfoLoaded, setUpdateRuntimeInfoLoaded] = useState(false);
  const updateRuntimeInfoRef = useRef<UpdateRuntimeInfo | null>(null);
  const updateRuntimeInfoPromiseRef = useRef<Promise<UpdateRuntimeInfo | null> | null>(null);

  const loadUpdateRuntimeInfo = useCallback(async (): Promise<UpdateRuntimeInfo | null> => {
    if (updateRuntimeInfoRef.current) {
      return updateRuntimeInfoRef.current;
    }
    if (!updateRuntimeInfoPromiseRef.current) {
      updateRuntimeInfoPromiseRef.current = invoke<UpdateRuntimeInfo>('get_update_runtime_info')
        .then((info) => {
          updateRuntimeInfoRef.current = info;
          setUpdateRuntimeInfo(info);
          return info;
        })
        .catch((error) => {
          console.error('[App] Failed to load update runtime info:', error);
          writeUpdateLog('warn', `加载更新运行时信息失败: error=${sanitizeUpdaterErrorMessage(error)}`);
          return null;
        })
        .finally(() => {
          updateRuntimeInfoPromiseRef.current = null;
          setUpdateRuntimeInfoLoaded(true);
        });
    }
    return updateRuntimeInfoPromiseRef.current;
  }, [writeUpdateLog]);

  useEffect(() => {
    void loadUpdateRuntimeInfo();
  }, [loadUpdateRuntimeInfo]);

  // The fork ships manually reviewed releases and never contacts the updater.
  const runUpdaterCheck = useCallback(async (_override?: UpdateRuntimeInfo | null): Promise<import('@tauri-apps/plugin-updater').Update | null> => null, []);

  return {
    updateRuntimeInfo, updateRuntimeInfoLoaded, updateRuntimeInfoRef,
    loadUpdateRuntimeInfo, runUpdaterCheck,
  };
}
