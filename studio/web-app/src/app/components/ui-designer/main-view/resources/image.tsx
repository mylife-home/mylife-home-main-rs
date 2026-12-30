import { SyntheticEvent, FunctionComponent, useState, useEffect, useCallback } from 'react';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';

import AutoSizer from '../../../lib/auto-sizer';
import { DisplayStyle } from './display';

export type Size = { width: number; height: number; };

const Viewport = styled('div', { shouldForwardProp: (prop) => prop !== 'fit' })<{ fit: boolean }>(({ fit }) => fit ? {
  overflow: 'hidden',

  '& > img': {
    width: '100%',
    height: '100%',
    objectFit: 'contain',
  },
} : {
  overflow: 'auto',
});

export interface ImageProps {
  source: string;
  style: DisplayStyle;
  onLoad: (e: SyntheticEvent<HTMLImageElement>) => void;
}

const Image: FunctionComponent<ImageProps> = ({ source, style, onLoad }) => {
  return (
    <Box sx={{ flex: '1 1 auto' }}>
      <AutoSizer>
        {({ height, width }) => (
          <Viewport style={{ height, width }} fit={style === 'fit'}>
            <img src={source} onLoad={onLoad} />
          </Viewport>
        )}
      </AutoSizer>
    </Box>
  );
};

export default Image;

export function useImageSizeWithElement(url: string): [Size | null, (e: SyntheticEvent<HTMLImageElement>) => void] {
  const [size, setSize] = useState<Size | null>(null);

  const onLoad = useCallback((e: SyntheticEvent<HTMLImageElement>) => {
    const { naturalWidth: width , naturalHeight: height } = e.currentTarget;
    setSize({ width, height });
  }, [setSize]);

  useEffect(() => {
    setSize(null);
  }, [url]);

  return [size, onLoad];
};
