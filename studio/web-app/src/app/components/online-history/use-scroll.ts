import { useEffect, useLayoutEffect, useRef, useState } from 'react';

import { HistoryItem } from '../../store/online-history/types';

export const ROW_HEIGHT = 28; // px
const BLOCK_SIZE = 20; // rows, the rows are drawn by blocks
const START_TOLERANCE = 5; // px

/** Row under the header */
interface Anchor {
  id: number;
  offset: number; // px, hidden part of the row
}

/**
 * Scroll of a long list with the newest items first.
 *
 * - Only the rows around the visible part are to be drawn, from start to end.
 * - At the start, the new items are shown. Else the visible rows do not move.
 */
export function useScroll(items: HistoryItem[]) {
  const scrollerRef = useRef<HTMLDivElement>(null);
  const anchorRef = useRef<Anchor | null>(null); // null at the start
  const [lastSeenId, setLastSeenId] = useState<number | null>(null); // null at the start
  const [firstBlock, setFirstBlock] = useState(0);
  const [visibleBlocks, setVisibleBlocks] = useState(0);

  const updateBlock = () => setFirstBlock(Math.floor(scrollerRef.current!.scrollTop / ROW_HEIGHT / BLOCK_SIZE));

  const handleScroll = () => {
    const { scrollTop, clientHeight } = scrollerRef.current!;
    if (!clientHeight) {
      return; // hidden tab
    }

    updateBlock();

    const index = Math.min(Math.floor(scrollTop / ROW_HEIGHT), items.length - 1);
    if (scrollTop <= START_TOLERANCE || index < 0) {
      anchorRef.current = null;
      setLastSeenId(null);
    } else {
      anchorRef.current = { id: items[index].id, offset: scrollTop - index * ROW_HEIGHT };
      setLastSeenId(current => current ?? items[0].id);
    }
  };

  const restoreScroll = () => {
    const anchor = anchorRef.current;
    scrollerRef.current!.scrollTop = anchor ? countNewer(items, anchor.id) * ROW_HEIGHT + anchor.offset : 0;
    updateBlock();
  };

  useLayoutEffect(restoreScroll, [items]);

  // The scroll is lost while the tab is hidden
  const restoreRef = useRef(restoreScroll);
  useLayoutEffect(() => {
    restoreRef.current = restoreScroll;
  });

  useEffect(() => {
    const scroller = scrollerRef.current!;
    const observer = new ResizeObserver(() => {
      if (scroller.clientHeight) {
        setVisibleBlocks(Math.ceil(scroller.clientHeight / ROW_HEIGHT / BLOCK_SIZE));
        restoreRef.current();
      }
    });

    observer.observe(scroller);
    return () => observer.disconnect();
  }, []);

  return {
    scrollerRef,
    start: Math.min(items.length, Math.max(0, firstBlock - 1) * BLOCK_SIZE),
    end: Math.min(items.length, (firstBlock + visibleBlocks + 2) * BLOCK_SIZE),
    newCount: lastSeenId === null ? null : countNewer(items, lastSeenId), // null at the start
    handleScroll,
    goToStart: () => scrollerRef.current!.scrollTo({ top: 0 }),
  };
}

function countNewer(items: HistoryItem[], id: number) {
  const index = items.findIndex(item => item.id <= id);
  return index === -1 ? items.length : index;
}
