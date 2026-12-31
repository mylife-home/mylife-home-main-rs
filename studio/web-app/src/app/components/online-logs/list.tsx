import { FunctionComponent, memo, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { styled } from '@mui/material/styles';
import Button from '@mui/material/Button';
import ArrowDownwardIcon from '@mui/icons-material/ArrowDownward';

import { LogError, LogItem } from '../../store/online-logs/types';
import { levels, findLevelByValue, getLevelStyle } from './levels';

const END_TOLERANCE = 10; // px
const BLOCK_SIZE = 100; // lines
const LINE_HEIGHT = 18; // px, when the text is not wrapped

// ch, the font has a fixed width
const TIME_WIDTH = 15;
const LEVEL_WIDTH = 6;
const INSTANCE_WIDTH = 26;
const NAME_WIDTH = 40;
const MESSAGE_START = TIME_WIDTH + LEVEL_WIDTH + INSTANCE_WIDTH + NAME_WIDTH + 4; // + the spaces

const Root = styled('div')({
  flex: 1,
  minHeight: 0,
  position: 'relative',
});

const Scroller = styled('div')({
  height: '100%',
  overflowY: 'auto',
});

const Lines = styled('div')(({ theme }) => ({
  fontFamily: 'monospace',
  fontSize: 12,
  letterSpacing: 0,
  lineHeight: `${LINE_HEIGHT}px`,

  // The browser skips the blocks out of the screen
  '& .block': {
    contentVisibility: 'auto',
    containIntrinsicHeight: `auto ${BLOCK_SIZE * LINE_HEIGHT}px`,
  },

  // Inline, for a line to be copied as a line. The wrapped text is aligned on the message
  '& .line': {
    paddingLeft: `calc(${MESSAGE_START}ch + ${theme.spacing(4)})`,
    paddingRight: theme.spacing(4),
    textIndent: `-${MESSAGE_START}ch`,
    whiteSpace: 'pre-wrap',
    overflowWrap: 'anywhere',

    '&:hover': {
      backgroundColor: theme.palette.action.hover,
    },
  },

  '& .cell': {
    display: 'inline-block',
    verticalAlign: 'top',
    textIndent: 0,
    whiteSpace: 'pre',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },

  '& .time': { width: `${TIME_WIDTH}ch` },
  '& .level': { width: `${LEVEL_WIDTH}ch` },
  '& .instance': { width: `${INSTANCE_WIDTH}ch` },
  '& .name': { width: `${NAME_WIDTH}ch` },

  '& .time, & .name': {
    color: theme.palette.text.secondary,
  },

  '& .error': {
    color: theme.palette.error.main,
  },

  ...Object.fromEntries(levels.map(level => [`& .level-${level.id}`, getLevelStyle(theme, level)])),
}));

const EndButton = styled(Button)(({ theme }) => ({
  position: 'absolute',
  bottom: theme.spacing(4),
  left: '50%',
  transform: 'translateX(-50%)',
  borderRadius: theme.spacing(4),
  textTransform: 'none',
}));

const List: FunctionComponent<{ items: LogItem[] }> = ({ items }) => {
  const { scrollerRef, linesRef, newCount, handleScroll, goToEnd } = useFollowEnd(items);
  const blocks = useMemo(() => splitInBlocks(items), [items]);

  return (
    <Root>
      <Scroller ref={scrollerRef} onScroll={handleScroll}>
        <Lines ref={linesRef}>
          {blocks.map(block => (
            <Block key={block.id} items={block.items} />
          ))}
        </Lines>
      </Scroller>

      {newCount !== null && (
        <EndButton variant="contained" color="primary" startIcon={<ArrowDownwardIcon />} onClick={goToEnd}>
          {newCount === 0 ? 'Aller à la fin' : newCount === 1 ? '1 nouvelle ligne' : `${newCount} nouvelles lignes`}
        </EndButton>
      )}
    </Root>
  );
};

export default List;

/** Keeps the end visible, unless the user has scrolled up */
function useFollowEnd(items: LogItem[]) {
  const scrollerRef = useRef<HTMLDivElement>(null);
  const linesRef = useRef<HTMLDivElement>(null);
  const [lastSeenId, setLastSeenId] = useState<number | null>(null); // null while following
  const followingRef = useRef(true);

  const scrollToEnd = () => {
    const scroller = scrollerRef.current!;
    scroller.scrollTop = scroller.scrollHeight;
  };

  const setFollowing = (following: boolean) => {
    if (following !== followingRef.current) {
      followingRef.current = following;
      setLastSeenId(following ? null : getLastId(items));
    }
  };

  const handleScroll = () => {
    const { scrollTop, scrollHeight, clientHeight } = scrollerRef.current!;

    // no size in a hidden tab
    if (clientHeight) {
      setFollowing(scrollHeight - scrollTop - clientHeight <= END_TOLERANCE);
    }
  };

  useLayoutEffect(() => {
    if (followingRef.current) {
      scrollToEnd();
    }
  }, [items]);

  // The height also changes with the window, and when the browser draws a block for the first time
  useEffect(() => {
    const observer = new ResizeObserver(() => {
      if (followingRef.current) {
        scrollToEnd();
      }
    });

    observer.observe(scrollerRef.current!);
    observer.observe(linesRef.current!);
    return () => observer.disconnect();
  }, []);

  return {
    scrollerRef,
    linesRef,
    newCount: lastSeenId === null ? null : countAfter(items, lastSeenId), // null while following
    handleScroll,
    goToEnd: () => {
      setFollowing(true);
      scrollToEnd();
    },
  };
}

function getLastId(items: LogItem[]) {
  return items.length ? Number(items[items.length - 1].id) : 0;
}

function countAfter(items: LogItem[], id: number) {
  let count = 0;
  while (count < items.length && Number(items[items.length - 1 - count].id) > id) {
    ++count;
  }

  return count;
}

interface LineBlock {
  id: number;
  items: LogItem[];
}

/** An item always goes in the same block, so that only the last block changes when lines arrive */
function splitInBlocks(items: LogItem[]) {
  const blocks: LineBlock[] = [];

  for (const item of items) {
    const id = Math.floor(Number(item.id) / BLOCK_SIZE);
    if (blocks[blocks.length - 1]?.id !== id) {
      blocks.push({ id, items: [] });
    }

    blocks[blocks.length - 1].items.push(item);
  }

  return blocks;
}

const Block = memo<{ items: LogItem[] }>(({ items }) => (
  <div className="block">
    {items.map(item => (
      <Line key={item.id} item={item} />
    ))}
  </div>
), (prev, next) => prev.items.length === next.items.length && prev.items.every((item, index) => item === next.items[index]));

const TIME_FORMAT: Intl.DateTimeFormatOptions = { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit', second: '2-digit' };
const timeFormat = new Intl.DateTimeFormat('fr-FR', TIME_FORMAT);
const fullTimeFormat = new Intl.DateTimeFormat('fr-FR', { ...TIME_FORMAT, year: 'numeric' });

// Titles rather than tooltip components, which are too heavy for that many lines
const Line = memo<{ item: LogItem }>(({ item }) => {
  const level = findLevelByValue(item.level);

  return (
    <div className="line">
      <span className="cell time" title={fullTimeFormat.format(item.time)}>{timeFormat.format(item.time)}</span>{' '}
      <span className="cell level"><span className={level && `level-${level.id}`}>{level ? level.id.toUpperCase() : item.level}</span></span>{' '}
      <span className="cell instance" title={item.instanceName}>{item.instanceName}</span>{' '}
      <span className="cell name" title={item.name}>{item.name}</span>{' '}
      {item.msg}
      {item.err && <span className="error"> {formatError(item.err)}</span>}
    </div>
  );
});

// The stack can be empty, or already contain the message
function formatError({ message, stack }: LogError) {
  return stack.includes(message) ? stack : [message, stack].filter(text => text).join('\n');
}
