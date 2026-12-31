import { FunctionComponent, ReactNode } from 'react';
import { useSelector } from 'react-redux';

import { AppState } from '../../../store/types';
import { getPlugin } from '../../../store/online-components-view/selectors';
import { StateIcon, ActionIcon, ConfigIcon } from '../../lib/icons';
import { LinkTarget } from '../common';
import { Title, Section, Fields, Info, Item } from './layout';

interface PluginProps {
  id: string;
  renderLink: (target: LinkTarget) => ReactNode;
}

const Plugin: FunctionComponent<PluginProps> = ({ id, renderLink }) => {
  const plugin = useSelector((state: AppState) => getPlugin(state, id));
  const { instance, configIds, stateIds, actionIds, config, members } = plugin;

  return (
    <>
      <Title type="plugin" title={plugin.display} usage={plugin.usage} />

      <Fields>
        <Info name="Instance" value={renderLink({ type: 'instance', id: instance, display: instance })} />
        <Info name="Version" value={plugin.version} />
        <Info name="Description" value={plugin.description} />
        <Info name="Composants" value={`${plugin.components.length}`} />
      </Fields>

      <Section icon={ConfigIcon} title="Configuration" count={configIds.length}>
        {configIds.map(name => <Item key={name} name={name} valueType={config[name].valueType} description={config[name].description} />)}
      </Section>

      <Section icon={StateIcon} title="États" count={stateIds.length}>
        {stateIds.map(name => <Item key={name} name={name} valueType={members[name].valueType} description={members[name].description} />)}
      </Section>

      <Section icon={ActionIcon} title="Actions" count={actionIds.length}>
        {actionIds.map(name => <Item key={name} name={name} valueType={members[name].valueType} description={members[name].description} />)}
      </Section>
    </>
  );
};

export default Plugin;
