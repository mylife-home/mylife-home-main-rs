import { useCallback } from 'react';

// react-dnd connectors return the node, which React does not allow from a ref callback
export function useDndRef(connect: (node: Element | null) => unknown) {
  return useCallback((node: Element | null) => {
    connect(node);
  }, [connect]);
}
