import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';

import { AppState } from '../../../store/types';
import { getPlugin, getComponent } from '../../../store/online-components-view/selectors';
import { StateIcon, ActionIcon } from '../../lib/icons';
import { Selection } from '../common';
import SelectionLink from '../selection-link';
import StateValue from '../state-value';
import { Title, Section, Fields, Info, Item } from './layout';
import ExecuteComponentAction from './execute-component-action';

const Component: FunctionComponent<{ id: string; onSelect: (selection: Selection) => void }> = ({ id, onSelect }) => {
  const component = useSelector((state: AppState) => getComponent(state, id));
  const plugin = useSelector((state: AppState) => getPlugin(state, component.plugin));
  const { display, instance } = component;
  const { stateIds, actionIds, members } = plugin;

  return (
    <>
      <Title type="component" title={display} usage={plugin.usage} />

      <Fields>
        <Info name="Instance" value={<SelectionLink target={{ type: 'instance', id: instance, display: instance }} onSelect={onSelect} />} />
        <Info name="Plugin" value={<SelectionLink target={{ type: 'plugin', id: plugin.id, display: plugin.display }} onSelect={onSelect} />} />
        <Info name="Version" value={plugin.version} />
        {plugin.description && <Info name="Description" value={plugin.description} />}
      </Fields>

      <Section icon={StateIcon} title="États" count={stateIds.length}>
        {stateIds.map(name => (
          // The key resets the value with the component, for it not to flash
          <Item
            key={`${id}:${name}`}
            name={name}
            valueType={members[name].valueType}
            description={members[name].description}
            value={<StateValue component={id} name={name} />}
            strong
          />
        ))}
      </Section>

      <Section icon={ActionIcon} title="Actions" count={actionIds.length}>
        {actionIds.map(name => (
          <Item
            key={`${id}:${name}`}
            name={name}
            valueType={members[name].valueType}
            description={members[name].description}
            value={<ExecuteComponentAction componentId={display} action={name} valueType={members[name].valueType} />}
          />
        ))}
      </Section>
    </>
  );
};

export default Component;
