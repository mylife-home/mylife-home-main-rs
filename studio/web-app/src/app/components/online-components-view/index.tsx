import { FunctionComponent, useCallback, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';

import { styled } from '@mui/material/styles';
import Divider from '@mui/material/Divider';

import { findOption, listOptions } from '../lib/criteria-options';
import SplitPane from '../lib/split-pane';
import { matchTextFilter } from '../lib/text-filter';
import { getComponents, getPlugins } from '../../store/online-components-view/selectors';
import { Selection } from './common';
import Criteria, { CriteriaDefinition, CriteriaOptions } from './criteria';
import List, { ListItem } from './list';
import Detail from './detail';

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',
});

const Panes = styled('div')({
  flex: 1,
  minHeight: 0,
  position: 'relative',
});

const defaultCriteria: CriteriaDefinition = {
  text: '',
  instance: null,
  plugin: null,
  usage: null,
};

const OnlineComponentsView: FunctionComponent = () => {
  const [selection, setSelection] = useState<Selection | null>(null);
  const [selectedCriteria, setCriteria] = useState(defaultCriteria);
  const { criteria, options, items } = useData(selectedCriteria);

  const handleSelect = useCallback((newSelection: Selection) => {
    setSelection(newSelection);

    // The list shows all the components of the selected instance, or of the selected plugin on all the instances
    const { type, display } = newSelection;
    if (type !== 'component') {
      setCriteria({ ...defaultCriteria, [type]: display });
    }
  }, []);

  return (
    <Root>
      <Criteria
        criteria={criteria}
        onChange={changes => setCriteria(prevState => ({ ...prevState, ...changes }))}
        options={options}
        count={items.length}
      />

      <Divider />

      <Panes>
        <SplitPane defaultSize="36%" minSize={300} primary="second">
          <List items={items} selection={selection} onSelect={handleSelect} />
          <Detail selection={selection} onSelect={handleSelect} />
        </SplitPane>
      </Panes>
    </Root>
  );
};

export default OnlineComponentsView;

function useData(selectedCriteria: CriteriaDefinition) {
  const components = useSelector(getComponents);
  const plugins = useSelector(getPlugins);

  const all = useMemo(() => Object.values(components).map((component): ListItem => {
    const plugin = plugins[component.plugin];
    return { id: component.id, name: component.display, instance: component.instance, plugin: plugin.display, usage: plugin.usage };
  }), [components, plugins]);

  return useMemo(() => {
    const options: CriteriaOptions = {
      instances: listOptions(all.map(item => item.instance)),
      plugins: listOptions(all.map(item => item.plugin)),
      usages: listOptions(all.map(item => item.usage)),
    };

    // An option can disappear with its last component
    const { text } = selectedCriteria;
    const instance = findOption(options.instances, selectedCriteria.instance);
    const plugin = findOption(options.plugins, selectedCriteria.plugin);
    const usage = findOption(options.usages, selectedCriteria.usage);

    const items = all.filter(item =>
      (!text || [item.name, item.instance, item.plugin].some(value => matchTextFilter(value, text))) &&
      (!instance || item.instance === instance) &&
      (!plugin || item.plugin === plugin) &&
      (!usage || item.usage === usage)
    );

    const criteria: CriteriaDefinition = { text, instance, plugin, usage };
    return { criteria, options, items };
  }, [all, selectedCriteria]);
}
