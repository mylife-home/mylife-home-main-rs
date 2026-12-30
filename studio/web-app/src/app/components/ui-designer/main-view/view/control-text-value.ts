import { useMemo } from 'react';
import type { UiControlTextContextItemData, UiControlTextData } from '../../../../api/project-manager';

export interface TestResult {
  result: string | null;
  compileError: Error | null;
  runtimeError: Error | null;
}

export function useTextValueDetails(format: string, context: UiControlTextContextItemData[]): TestResult {
  interface CompileResult {
    executor: ((...args: any[]) => string) | null; // null on compile error
    compileError: Error | null;
  }

  const { executor, compileError } = useMemo((): CompileResult => {
    const argNames = context.map(item => item.id).join(',');
  
    try {
      const executor = new Function(argNames, format) as (...args: any[]) => string;
      return { executor, compileError: null };
    } catch (err) {
      return { executor: null, compileError: err as Error };
    }
  }, [format, context]);

  return useMemo((): TestResult => {
    if (!executor) {
      return { result: null, compileError, runtimeError: null };
    }

    const args = context.map(item => item.testValue);
    try {
      const result = executor(...args);

      if (typeof result !== 'string') {
        throw new Error(`Result type is not a string: '${result}'`);
      }

      return { result, compileError: null, runtimeError: null };
    } catch (err) {
      return { result: null, compileError: null, runtimeError: err as Error };
    }

  }, [context, executor, compileError]);
}

export function useTextValue(text: UiControlTextData) {
  const { result, compileError, runtimeError } = useTextValueDetails(text.format, text.context);
  return compileError?.message || runtimeError?.message || result;
}