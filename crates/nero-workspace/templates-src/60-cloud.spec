JOB Cloud and DevOps

@ k8s-pod-crashloop | Kubernetes pod in CrashLoopBackOff
S Kubernetes
I A pod restarts again and again. Read its previous log and events: the cause is usually a bad
I config, a missing secret, a failing probe or too little memory.
V NAMESPACE | Namespace | | !
V POD | Pod | | !
- describe | Describe | shell
e Last state, exit code, reason (OOMKilled, Error) and events read
c sh
| kubectl -n {{NAMESPACE}} describe pod {{POD}} | sed -n '/State:/,/Events:/p;/Events:/,$p'
f reason | Reason | choice | ! | OOMKilled, Error exit, Probe failing, Image pull, Config or secret, Other
- logs | Previous log | shell
e The error in the log of the crashed container
c sh
| kubectl -n {{NAMESPACE}} logs {{POD}} --previous --tail=100
- recent | Recent change | shell
e The last rollout and what it changed
c sh
| kubectl -n {{NAMESPACE}} rollout history deploy/<name>
- fix | Fix or roll back | gate
e Agreed: roll back, fix the config, or raise limits
- check | Check | shell
e Pods Running and Ready; restarts stop growing
c sh
| kubectl -n {{NAMESPACE}} get pods -w

@ k8s-cluster-upgrade | Kubernetes cluster upgrade
S Kubernetes
T a day of preparation, hours of window | each minor version | the platform team
I One minor version at a time: control plane first, then node pools, with deprecated APIs removed
I from the manifests before.
V CLUSTER | Cluster | | !
V TARGET | Target version | | !
- deprecated | Deprecated APIs | shell
e No manifest uses an API removed in {{TARGET}}
c sh
| pluto detect-all-in-cluster --target-versions k8s={{TARGET}}
- addons | Add-ons compatible | manual
e Ingress, CNI, CSI, cert-manager and operators support {{TARGET}}
- pdb | Disruption budgets | shell
e Every important deployment has a PodDisruptionBudget allowing one pod down
c sh
| kubectl get pdb -A
- control | Control plane | manual | high
e Control plane on {{TARGET}}
- nodes | Node pools one at a time | manual | high
e Each pool upgraded with surge; workloads healthy before the next
- check | Check | shell
e All nodes on {{TARGET}}; no pods pending
c sh
| kubectl get nodes; kubectl get pods -A --field-selector=status.phase!=Running

@ k8s-certificate-expiry | Kubernetes certificates about to expire
S Kubernetes
I On kubeadm clusters the control plane certificates last a year. Renew them before they expire or
I the API stops answering.
V CONTROL_NODE | Control plane node | | !
- check | Expiry dates | shell
e Expiry of each certificate written down
c sh
| ssh {{CONTROL_NODE}} "sudo kubeadm certs check-expiration"
- backup | Back up /etc/kubernetes | shell
e A copy of /etc/kubernetes/pki and the kubeconfigs
c sh
| ssh {{CONTROL_NODE}} "sudo tar czf /root/k8s-pki-$(date +%F).tgz /etc/kubernetes"
- renew | Renew | shell | medium
e All certificates renewed
c sh
| ssh {{CONTROL_NODE}} "sudo kubeadm certs renew all"
- restart | Restart the control plane pods | shell | medium
e API server, controller manager, scheduler and etcd restarted with the new certificates
- check-after | Check | shell
e kubectl works; new expiry dates a year away
c sh
| kubectl get nodes

@ docker-image-vulnerability | Container image with a critical vulnerability
S Containers
I A scanner found a critical CVE in an image in use. Check whether it is reachable, rebuild on a
I patched base, and roll out.
V IMAGE | Image | | !
- scan | Scan | shell
e The CVE, the package and the fixed version known
c sh
| trivy image --severity CRITICAL,HIGH {{IMAGE}}
f cve | CVE | text | !
- where | Where it runs | shell
e Every workload using {{IMAGE}}
c sh
| kubectl get pods -A -o jsonpath='{range .items[*]}{.metadata.namespace}{" "}{.metadata.name}{" "}{.spec.containers[*].image}{"\n"}{end}' | grep {{IMAGE}}
- exposure | Exposure | manual
e Whether the vulnerable code is reachable from outside
- rebuild | Rebuild and roll out | manual | medium
e Image rebuilt on a patched base; rolled out
- check | Check | shell
e The scan is clean
c sh
| trivy image --severity CRITICAL {{IMAGE}}

@ terraform-change | Terraform change applied
S Infrastructure as code
I Applies an infrastructure change from a reviewed plan, never an apply that plans again by itself.
V WORKSPACE | Terraform workspace | | !
- plan | Plan | shell
e Saved plan; additions, changes and destroys counted
c sh
| terraform workspace select {{WORKSPACE}} && terraform plan -out=change.tfplan
f destroys | Resources destroyed | number | !
- review | Review | gate
e A second person reviewed the plan, especially every destroy and replace
- apply | Apply the saved plan | shell | high
e Apply finished
x Apply the previous commit's configuration
c sh
| terraform apply change.tfplan
- drift | No drift left | shell
e A new plan shows no changes
c sh
| terraform plan -detailed-exitcode

@ ansible-playbook-run | Ansible playbook run on production
S Infrastructure as code
I Runs a playbook in check mode first, then on one host, then on the rest.
V PLAYBOOK | Playbook | | !
V LIMIT | Hosts | | !
- check | Check mode | shell
e The diff of what would change read
c sh
| ansible-playbook {{PLAYBOOK}} --limit {{LIMIT}} --check --diff
- canary | One host | shell | medium
e Ran on one host; service checked
c sh
| ansible-playbook {{PLAYBOOK}} --limit "$(echo {{LIMIT}} | cut -d, -f1)"
- rest | The rest | shell | medium
e Ran on all hosts with no failed task
c sh
| ansible-playbook {{PLAYBOOK}} --limit {{LIMIT}}
- verify | Verify | manual
e Services healthy on every host

@ secrets-rotation-cloud | Cloud access key rotation
S Cloud
I Replaces a cloud access key: create the new one, move every user to it, watch the old one's
I last use, then delete it.
V KEY_OWNER | User or service account | | !
- usage | Where it is used | manual
e Every system using the key listed
- create | New key | manual | medium
e New key created and stored in the vault
- move | Move users | manual | medium
e Every system uses the new key
- quiet | Old key unused | manual
e The old key's last-used date is before the move
- delete | Delete the old key | manual | high
e Old key disabled, then deleted after a week

@ cloud-cost-spike | Cloud cost spike
S Cloud
I The bill jumped. Find the service and the resource, and whether it was planned.
V ACCOUNT | Account or subscription | | !
- where | Which service | manual
e The service and region behind the increase (cost explorer by service, by day)
- what | Which resource | manual
e The resources, tags and owners
- planned | Planned or not | gate
e The owner says planned, a mistake, or an attack
- act | Act | manual | medium
e Stopped, resized, or a budget alert added
- prevent | Prevent | manual
e Budget alerts and tag rules in place

@ cloud-region-failover | Cloud service moved to another region
S Cloud
I Runs a service from the secondary region when the primary region fails: data replica promoted,
I DNS moved, capacity scaled.
V SERVICE | Service | | !
- decide | Decide | gate | high
e The incident commander decided to fail over
- data | Promote the data | manual | high
e Database replica in the second region promoted
- scale | Scale the compute | manual
e Compute in the second region scaled to full load
- dns | Move traffic | manual | high
e DNS or global load balancer points to the second region
- check | Check | manual
e Synthetic checks pass from outside

@ ci-pipeline-broken | CI pipeline broken on the main branch
S Releases
I The main branch is red and nobody can merge. Find the first failing commit, revert it if the fix is
I not quick, and get main green.
V REPO | Repository | | !
- first | First red run | manual
e The first failing commit and its author found
- flaky | Flaky or real | manual
e A re-run tells a flaky test from a real failure
f kind | Kind | choice | ! | Real failure, Flaky test, Infrastructure
- decide | Fix or revert | gate
e Agreed: a quick fix, or revert the commit
- green | Main green | manual
e The pipeline passes on main
- follow | Follow up | manual
e A ticket for the flaky test or the root cause

@ release-rollback | Application release rolled back
S Releases
I A release made things worse. Roll back first, investigate after: the previous version is known to
I work.
V SERVICE | Service | | !
V PREVIOUS | Previous version | | !
- decide | Decide | gate | high
e The release owner decided to roll back
- schema | Database changes | manual
e Whether the release changed the database, and if the old version runs on the new schema
- rollback | Roll back | shell | high
e {{PREVIOUS}} deployed everywhere
c sh
| kubectl -n prod rollout undo deploy/{{SERVICE}}
- check | Check | manual
e Error rate and latency back to before
- post | Post-incident | manual
e A ticket with what went wrong
