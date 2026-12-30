import React, { FunctionComponent, useContext, useMemo, useEffect, useState } from 'react';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import Divider from '@mui/material/Divider';
import { SimpleTreeView } from '@mui/x-tree-view/SimpleTreeView';

import AutoSizer from '../../lib/auto-sizer';
import { NodeType, Selection } from '../common';
import { ConfigContext, makeNodeId, NodeRepository, NodeRepositoryContext, Type, Config } from './common';
import TypeSelector from './type-selector';
import Actions from './actions';
import { Instances, Plugins, Components } from './nodes';

export type OnNodeClick = (type: NodeType, id: string) => void;

export interface TreeViewProps {
  selection: Selection | null;
  onSelect: (selection: Selection | null) => void;
}

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',
});

const TreeView: FunctionComponent<TreeViewProps> = ({ selection, onSelect }) => {
  const [type, setType] = useState<Type>('instances-plugins-components');
  const [expanded, setExpanded] = useState<string[]>([]);

  const config = useMemo(() => buildConfig(type), [type]);
  const nodeRepository = useMemo(() => new Map<string, { type: string; id: string }>() as NodeRepository, []);

  const handleToggle = (event: React.SyntheticEvent | null, itemIds: string[]) => {
    setExpanded(itemIds);
  };

  const selected = selection ? makeNodeId(selection.type, selection.id) : null;

  const handleSelect = (event: React.SyntheticEvent | null, itemId: string | null) => {
    onSelect((itemId && nodeRepository.get(itemId)) || null);
  };

  const handleCollapse = () => {
    setExpanded([]);
  };

  // only next sub-level of nodes are loaded
  // so expand all will only expand the next level
  const handleExpand = () => {
    setExpanded(Array.from(nodeRepository.keys()));
  };

  useEffect(() => {
    setExpanded([]);
    onSelect(null);
  }, [type]);

  return (
    <Root>
      <TypeSelector type={type} setType={setType} />
      <Actions onCollapse={handleCollapse} onExpand={handleExpand} />

      <Divider />

      <Box sx={{ flex: 1 }}>
        <AutoSizer>
          {({ height, width }) => (
            <ConfigContext.Provider value={config}>
              <NodeRepositoryContext.Provider value={nodeRepository}>
                <SimpleTreeView
                  style={{ height, width }}
                  multiSelect={false}
                  expandedItems={expanded}
                  selectedItems={selected}
                  onExpandedItemsChange={handleToggle}
                  onSelectedItemsChange={handleSelect}
                  sx={{ overflowY: 'auto' }}
                >
                  <RootNodes />
                </SimpleTreeView>
              </NodeRepositoryContext.Provider>
            </ConfigContext.Provider>
          )}
        </AutoSizer>
      </Box>
    </Root>
  );
};

export default TreeView;

function buildConfig(type: Type): Config {
  switch (type) {
    case 'instances-plugins-components':
      return {
        root: 'instances',
        instance: { components: false, plugins: true },
        plugin: { components: true },
        component: { plugin: false, states: true },
      };

    case 'instances-components':
      return {
        root: 'instances',
        instance: { components: true, plugins: false },
        plugin: { components: false },
        component: { plugin: true, states: true },
      };

    case 'plugins-components':
      return {
        root: 'plugins',
        instance: { components: false, plugins: false },
        plugin: { components: true },
        component: { plugin: false, states: true },
      };

    case 'components':
      return {
        root: 'components',
        instance: { components: false, plugins: false },
        plugin: { components: false },
        component: { plugin: true, states: true },
      };
  }
}

const RootNodes: FunctionComponent = () => {
  const { root } = useContext(ConfigContext);
  switch (root) {
    case 'instances':
      return <Instances />;
    case 'plugins':
      return <Plugins />;
    case 'components':
      return <Components />;
  }
};
