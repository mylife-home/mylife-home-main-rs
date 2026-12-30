import { FunctionComponent, ReactNode, useState } from 'react';
import { darken, styled } from '@mui/material/styles';
import { SplitPane as BaseSplitPane, SplitPaneProps as BaseSplitPaneProps, Pane, Size } from 'react-split-pane';

const RESIZER_WIDTH = 5;
const RESIZER_MARGIN = (RESIZER_WIDTH - 1) / 2;

// The library takes the style of the divider as a class name
const StyledSplitPane = styled(({ className, ...props }: BaseSplitPaneProps) => <BaseSplitPane dividerClassName={className} {...props} />)(({ theme }) => ({
  backgroundColor: darken(theme.palette.background.paper, 0.1),
  zIndex: 1,
  boxSizing: 'border-box',
  backgroundClip: 'padding-box',

  marginLeft: -RESIZER_MARGIN,
  marginRight: -RESIZER_MARGIN,

  borderLeft: `${RESIZER_MARGIN}px solid transparent`,
  borderRight: `${RESIZER_MARGIN}px solid transparent`,

  '&:hover': {
    backgroundColor: darken(theme.palette.background.paper, 0.2),
  }
}));

export interface SplitPaneProps {
  // Pane which keeps its size when the container is resized, the other one fills the space left
  primary?: 'first' | 'second';
  defaultSize: Size;
  minSize: Size;
  children: [ReactNode, ReactNode];
}

// Two panes side by side
const SplitPane: FunctionComponent<SplitPaneProps> = ({ primary = 'first', defaultSize, minSize, children }) => {
  const [size, setSize] = useState(defaultSize);
  const primaryIndex = primary === 'first' ? 0 : 1;

  return (
    <StyledSplitPane
      style={{ position: 'absolute' }}
      dividerStyle={{ width: RESIZER_WIDTH }}
      onResize={sizes => setSize(sizes[primaryIndex])}
    >
      {children.map((child, index) => (
        <Pane key={index} style={{ overflow: 'visible' }} {...(index === primaryIndex && { size, minSize })}>
          {child}
        </Pane>
      ))}
    </StyledSplitPane>
  );
};

export default SplitPane;
