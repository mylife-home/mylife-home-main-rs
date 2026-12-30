import React, { FunctionComponent, PropsWithChildren, useRef, createContext, useContext } from 'react';
import { darken, styled } from '@mui/material/styles';
import Box from '@mui/material/Box';

import MuiTabs from '@mui/material/Tabs';
import MuiTab from '@mui/material/Tab';
import IconButton from '@mui/material/IconButton';

import Close from '@mui/icons-material/Close';

import { useDrag, useDrop, DropTargetMonitor } from 'react-dnd';

const TABS_HEIGHT = 36;

const TabRoot = styled(MuiTab, { shouldForwardProp: (prop) => prop !== 'dropTarget' })<{ component?: React.ElementType; dropTarget: boolean }>(({ theme, dropTarget }) => {
  const { paper } = theme.palette.background;
  const dropColor = darken(paper, 0.1);

  return {
    borderLeft: `1px solid ${paper}`,
    borderRight: `1px solid ${paper}`,
    minHeight: TABS_HEIGHT,
    height: TABS_HEIGHT,
    flexDirection: 'row',
    backgroundColor: dropTarget ? dropColor : undefined,

    '&.Mui-selected': {
      backgroundColor: dropTarget ? dropColor : paper,
    },
  };
});

const TabsRoot = styled(MuiTabs)(({ theme }) => ({
  minHeight: TABS_HEIGHT,
  height: TABS_HEIGHT,
  backgroundColor: theme.palette.grey[100],

  '& .MuiTabs-indicator': {
    display: 'none',
  },
}));

const tabSymbol = Symbol('dnd-tab');

interface DragItem {
  id: string;
}

interface TabProps {
  id: string;
  text: React.ReactNode;
  index: number;
  onClose?: (id: string) => void;
  onMove: (id: string, position: number) => void;
  onSelect: (id: string) => void;
  value: string; // used by MuiTabs on its children
}

const Tab = ({ id, text, index, onClose, onMove, onSelect, ...props }: TabProps) => {
  const ref = useRef<HTMLDivElement>(null);

  const [{ isHovered }, drop] = useDrop({
    accept: tabSymbol,
    drop(item: DragItem) {
      const dragId = item.id;
      const dropIndex = index;
      onMove(dragId, dropIndex);
    },
    canDrop: (item: DragItem) => {
      return item.id !== id;
    },
    collect: (monitor: DropTargetMonitor<DragItem>) => ({
      isHovered: monitor.isOver() && monitor.getItem().id !== id
    })
  });

  const [, drag] = useDrag({
    type: tabSymbol,
    item: () => {
      onSelect(id);
      return { id };
    }
  });

  drag(drop(ref));

  return (
    <TabRoot
      {...props} // must forward other props that are set by MuiTabs on its children (value, selected)
      disableRipple
      dropTarget={isHovered}
      ref={ref}
      component='div'
      onMouseDown={(e: React.MouseEvent) => {
        if (onClose && e.button === 1) {
          // Middle button
          onClose(id);
        }
      }}
      label={
        <>

          <Box component="span" sx={{ flex: 1 }}>
            {text}
          </Box>

          {onClose && (
            <IconButton sx={{ p: 1.5, mr: -3 }} onClick={(e) => {
              e.stopPropagation();
              onClose(id);
            }}>
              <Close/>
            </IconButton>
          )}
          
        </>
      }
    />
  );
};

interface TabsProps {
  value?: any;
  onChange?: (event: React.ChangeEvent<{}>, value: any) => void;
}

const Tabs: FunctionComponent<PropsWithChildren<TabsProps>> = ({ value, onChange, children }) => {
  return (
    <TabsRoot
      value={value}
      onChange={onChange}
      indicatorColor='primary'
      textColor='primary'
      variant='scrollable'
      scrollButtons='auto'
    >
      {children}
    </TabsRoot>
  );
};

export interface TabPanelItem {
  readonly id: string;
  readonly title: React.ReactNode;
  readonly index: number;
  readonly closable: boolean;
}

export interface TabPanelProps {
  className?: string;
  items: TabPanelItem[];
  selectedId: string | null;
  onClose: (id: string) => void;
  onMove: (id: string, position: number) => void;
  onSelect: (id: string) => void;
  panelComponent: React.ElementType;
}

const Root = styled('div')(({ theme }) => ({
  display: 'flex',
  flexDirection: 'column',
  backgroundColor: theme.palette.background.paper,
}));

const Panel = styled('div')({
  flex: 1,
  position: 'relative',
});

export const TabIdContext = createContext<string>(null!); // always read inside a tab

export function useTabPanelId() {
  return useContext(TabIdContext);
}

const TabPanel: FunctionComponent<TabPanelProps> = ({ className, items, selectedId, onClose, onMove, onSelect, panelComponent }) => {
  const PanelComponent = panelComponent;

  const handleTabChange = (_event: unknown, newId: string) => onSelect(newId);

  return (
    <Root className={className}>
      <Tabs value={selectedId} onChange={handleTabChange}>
        {items.map((item) => (
          <Tab 
            key={item.id}
            value={item.id}
            id={item.id}
            text={item.title}
            index={item.index}
            onClose={item.closable ? onClose : undefined}
            onMove={onMove}
            onSelect={onSelect}
          />
        ))}
      </Tabs>

      {items.map((item) => (
        <Panel
          key={item.id}
          role='tabpanel'
          hidden={selectedId !== item.id}
        >
          <TabIdContext.Provider value={item.id}>
            <PanelComponent />
          </TabIdContext.Provider>
        </Panel>
      ))}
    </Root>
  );
};

export default TabPanel;
