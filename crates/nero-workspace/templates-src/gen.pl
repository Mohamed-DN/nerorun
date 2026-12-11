#!/usr/bin/env perl
# Builds the runbook templates from the compact specs in this folder.
#
#   perl gen.pl          writes ../templates/<slug>.md for every spec entry and
#                        ../src/template_list.rs (jobs, sections, and the include_str! table)
#
# Each *.spec file starts with `JOB <name>` and holds templates:
#
#   @ slug | Title
#   S Section name
#   T time | how often | who           (optional, becomes one line under the introduction)
#   I Introduction paragraph (several I lines join into one paragraph; a blank I starts a new one)
#   V ID | Label | default | !         (! = required; default may be empty)
#   - step-id | Step title | kind | risk | needs    (needs: empty = the step before, "-" = none,
#                                                   or ids separated by commas)
#   e What is expected when the step is done
#   x If it goes wrong (rollback)
#   f field-id | Label | kind | ! | choice a, choice b
#   c sql | sh | text                  (the language of the code lines that follow)
#   | a line of code (the "| " is removed)
#   n A note written under the step, as Markdown
#
# `existing.map` gives the job and section of templates written by hand (`= slug | Job | Section`).
# The jobs come in the order of JOB_ORDER, the sections in the order they first appear.
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;

my $here = dirname(File::Spec->rel2abs($0));
my $out_dir = "$here/../templates";
my @JOB_ORDER = (
  'Oracle DBA', 'PostgreSQL DBA', 'Other databases', 'Systems', 'Network', 'Cloud and DevOps',
  'Incidents and SRE', 'Security', 'Project management', 'Service desk', 'Legal', 'Consulting',
  'Compliance and privacy', 'Business operations',
);
my %job_rank = map { $JOB_ORDER[$_] => $_ } 0 .. $#JOB_ORDER;

my @entries;    # { slug, job, section, file? }
my %seen;
my $next_id = 0x1000;
my $errors = 0;
sub fail { print STDERR "error: $_[0]\n"; $errors++; }


my $md_count = 0;
opendir(my $dh, $here) or die $!;
my @specs = map { "$here/$_" } sort grep { /\.spec$/ } readdir $dh;
closedir $dh;
for my $spec (@specs) {
  open my $f, '<:encoding(UTF-8)', $spec or die "$spec: $!";
  my ($job, $t, $step);
  my $flush = sub {
    return unless $t;
    write_template($t);
    push @entries, { slug => $t->{slug}, job => $job, section => $t->{section} };
    $t = undef;
  };
  while (my $line = <$f>) {
    chomp $line; $line =~ s/\r$//;
    next if $line =~ /^\s*$/ && !($t && $t->{code_open});
    if ($line =~ /^JOB\s+(.+?)\s*$/) { $flush->(); $job = $1; fail("$spec: unknown job $job") unless exists $job_rank{$job}; next; }
    if ($line =~ /^@\s*(\S+)\s*\|\s*(.+?)\s*$/) {
      $flush->();
      fail("$1 listed twice") if $seen{$1}++;
      $t = { slug => $1, title => $2, intro => [''], vars => [], steps => [], id => $next_id++, file => $spec };
      next;
    }
    next if $line =~ /^#/;
    fail("$spec: text before the first template: $line"), next unless $t;
    my ($tag, $rest) = $line =~ /^(\S)\s?(.*)$/;
    $rest //= '';
    if ($tag eq '|') { push @{ $step->{code} }, $rest; next; }
    if ($tag eq 'S') { $t->{section} = $rest; }
    elsif ($tag eq 'T') { $t->{time} = $rest; }
    elsif ($tag eq 'I') { if ($rest eq '') { push @{ $t->{intro} }, '' } else { $t->{intro}[-1] .= ($t->{intro}[-1] eq '' ? '' : ' ') . $rest } }
    elsif ($tag eq 'V') {
      my ($id, $label, $def, $req) = map { s/^\s+|\s+$//gr } (split(/\|/, $rest, -1), '', '', '');
      push @{ $t->{vars} }, { id => $id, label => $label, default => $def, required => ($req eq '!') };
    }
    elsif ($tag eq '-' || $tag eq '+') {
      my ($id, $title, $kind, $risk, $needs) = map { defined $_ ? s/^\s+|\s+$//gr : '' } split(/\|/, $rest, -1);
      $step = { id => $id, title => $title, kind => $kind || 'manual', risk => $risk || 'low', needs => $needs // '', fields => [], code => [], sub => ($tag eq '+') };
      push @{ $t->{steps} }, $step;
    }
    elsif ($tag eq 'e') { $step->{expected} = $rest; }
    elsif ($tag eq 'x') { $step->{rollback} = $rest; }
    elsif ($tag eq 'n') { push @{ $step->{notes} }, $rest; }
    elsif ($tag eq 'c') { $step->{lang} = $rest; }
    elsif ($tag eq 'f') {
      my ($id, $label, $kind, $req, $choices) = map { defined $_ ? s/^\s+|\s+$//gr : '' } split(/\|/, $rest, -1);
      push @{ $step->{fields} }, { id => $id, label => $label, kind => $kind || 'text', required => ($req // '') eq '!', choices => $choices // '' };
    }
    else { fail("$spec: unknown line in $t->{slug}: $line"); }
  }
  $flush->();
  close $f;
}

# Hand-written templates.
open my $map, '<', "$here/existing.map" or die "existing.map: $!";
while (<$map>) {
  chomp; s/\r$//;
  next unless /^=\s*(\S+)\s*\|\s*([^|]+?)\s*\|\s*(.+?)\s*$/;
  fail("$1 listed twice") if $seen{$1}++;
  fail("$1: no such file") unless -f "$out_dir/$1.md";
  fail("$1: unknown job $2") unless exists $job_rank{$2};
  push @entries, { slug => $1, job => $2, section => $3 };
}
close $map;

sub yq {    # a YAML scalar, quoted when it needs to be
  my $s = shift;
  return '""' if $s eq '';
  return $s if $s =~ /^[A-Za-z0-9][A-Za-z0-9 ._\/()%+,=@-]*$/ && $s !~ /:\s/ && $s !~ /^(true|false|null|yes|no|on|off)$/i && $s !~ /^\d+(\.\d+)?$/;
  $s =~ s/\\/\\\\/g; $s =~ s/"/\\"/g;
  return "\"$s\"";
}

sub write_template {
  my $t = shift;
  my $slug = $t->{slug};
  fail("$slug: no section") unless $t->{section};
  fail("$slug: fewer than 4 steps") if @{ $t->{steps} } < 4;
  my %vars = map { $_->{id} => 1 } @{ $t->{vars} };
  my %steps;
  my ($prev, $prev_sub);
  my $o = '';
  $o .= "---\n";
  $o .= sprintf("id: 0193a5f0-0000-7000-8000-%012x\n", $t->{id});
  $o .= 'title: ' . yq($t->{title}) . "\n";
  $o .= "revision: 1\n";
  if (@{ $t->{vars} }) {
    $o .= "variables:\n";
    for my $v (@{ $t->{vars} }) {
      $o .= "  - id: $v->{id}\n    label: " . yq($v->{label}) . "\n";
      $o .= '    default: ' . yq($v->{default}) . "\n" if $v->{default} ne '';
      $o .= "    required: true\n" if $v->{required};
    }
  }
  $o .= "---\n\n# $t->{title}\n\n";
  my @paras = grep { $_ ne '' } @{ $t->{intro} };
  fail("$slug: no introduction") unless @paras;
  $o .= join("\n\n", map { wrap($_) } @paras) . "\n";
  if ($t->{time}) {
    my ($time, $often, $who) = map { s/^\s+|\s+$//gr } split(/\|/, $t->{time});
    $o .= "\n" . wrap(join(' ', grep { $_ } ("Takes $time.", ($often ? ucfirst($often) . '.' : ''), ($who ? "Run by $who." : '')))) . "\n";
  }
  my @steps = @{ $t->{steps} };
  for my $i (0 .. $#steps) {
    my $s = $steps[$i];
    fail("$slug: step $s->{id} twice") if $steps{ $s->{id} }++;
    fail("$slug/$s->{id}: kind $s->{kind}") unless $s->{kind} =~ /^(manual|shell|sql|gate|group)$/;
    fail("$slug/$s->{id}: a sub-step outside a group") if $s->{sub} && !defined $prev_sub;
    fail("$slug/$s->{id}: a group has no code or fields") if $s->{kind} eq 'group' && (@{ $s->{code} } || @{ $s->{fields} });
    fail("$slug/$s->{id}: risk $s->{risk}") unless $s->{risk} =~ /^(low|medium|high)$/;
    fail("$slug/$s->{id}: a gate has no fields") if $s->{kind} eq 'gate' && @{ $s->{fields} };
    fail("$slug/$s->{id}: a gate has no code") if $s->{kind} eq 'gate' && @{ $s->{code} };
    fail("$slug/$s->{id}: no expected result") unless $s->{expected} || $s->{kind} eq 'group';
    my $before = $s->{sub} ? ($prev_sub eq '' ? undef : $prev_sub) : $prev;
    my @needs = $s->{needs} eq '-' ? () : $s->{needs} eq '' ? (defined $before ? ($before) : ()) : split(/\s*,\s*/, $s->{needs});
    for my $n (@needs) { fail("$slug/$s->{id}: needs unknown step $n") unless $steps{$n}; }
    $o .= "\n" . ($s->{sub} ? '###' : '##') . " $s->{title} {#$s->{id}}\n\n```nero\nkind: $s->{kind}\n";
    $o .= "risk: $s->{risk}\n" if $s->{risk} ne 'low' && $s->{kind} ne 'group';
    $o .= 'depends_on: [' . join(', ', @needs) . "]\n" if @needs;
    $o .= 'expected: ' . yq($s->{expected}) . "\n" if $s->{expected};
    $o .= 'rollback: ' . yq($s->{rollback}) . "\n" if $s->{rollback};
    if (@{ $s->{fields} }) {
      $o .= "fields:\n";
      for my $fl (@{ $s->{fields} }) {
        fail("$slug/$s->{id}/$fl->{id}: kind $fl->{kind}") unless $fl->{kind} =~ /^(text|number|datetime|choice|checkbox|task)$/;
        $o .= "  - id: $fl->{id}\n    label: " . yq($fl->{label}) . "\n    kind: $fl->{kind}\n";
        $o .= "    required: true\n" if $fl->{required};
        if ($fl->{kind} eq 'choice') {
          my @c = map { s/^\s+|\s+$//gr } split(/,/, $fl->{choices});
          fail("$slug/$s->{id}/$fl->{id}: a choice needs choices") unless @c > 1;
          $o .= "    choices: [" . join(', ', map { yq($_) } @c) . "]\n";
        }
      }
    }
    $o .= "final: true\n" if $i == $#steps;
    $o .= "```\n";
    if (@{ $s->{code} }) {
      my $lang = $s->{lang} || ($s->{kind} eq 'sql' ? 'sql' : 'sh');
      $o .= "\n```$lang\n" . join("\n", @{ $s->{code} }) . "\n```\n";
    }
    if ($s->{notes}) { $o .= "\n" . join("\n", @{ $s->{notes} }) . "\n"; }
    if ($s->{sub}) { $prev_sub = $s->{id}; } else { $prev = $s->{id}; $prev_sub = $s->{kind} eq 'group' ? '' : undef; }
  }
  # Every {{VAR}} used must be declared.
  my %used = map { $_ => 1 } $o =~ /\{\{\s*([A-Za-z_][A-Za-z0-9_]*)\s*\}\}/g;
  for my $u (sort keys %used) { fail("$slug: {{$u}} is not declared") unless $vars{$u}; }
  open my $w, '>:encoding(UTF-8)', "$out_dir/$slug.md" or die "$slug: $!";
  print $w $o;
  close $w;
  $md_count++;
}

sub wrap {    # wrap a paragraph at 100 columns
  my @words = split /\s+/, shift;
  my ($line, @lines) = ('');
  for my $w (@words) {
    if (length($line) + length($w) + 1 > 100 && $line ne '') { push @lines, $line; $line = $w; }
    else { $line = $line eq '' ? $w : "$line $w"; }
  }
  push @lines, $line if $line ne '';
  return join("\n", @lines);
}

exit 1 if $errors;

# The table for templates.rs: jobs in JOB_ORDER, sections in order of first appearance.
my (%sections, %order);
my $k = 0;
for my $e (@entries) {
  push @{ $sections{ $e->{job} } }, $e->{section} unless grep { $_ eq $e->{section} } @{ $sections{ $e->{job} } || [] };
  $e->{order} = $k++;
}
my @sorted = sort {
  $job_rank{ $a->{job} } <=> $job_rank{ $b->{job} }
    || (grep_index($sections{ $a->{job} }, $a->{section}) <=> grep_index($sections{ $b->{job} }, $b->{section}))
    || $a->{order} <=> $b->{order}
} @entries;
sub grep_index { my ($list, $x) = @_; for my $i (0 .. $#$list) { return $i if $list->[$i] eq $x } return 999 }

open my $rs, '>', "$here/../src/template_list.rs" or die $!;
print $rs "// Generated by templates-src/gen.pl. Do not edit: change the specs and run it again.\n\n";
print $rs "/// The jobs and, for each, its sections, in the order a gallery shows them.\n";
print $rs "pub const JOBS: &[(&str, &[&str])] = &[\n";
for my $j (grep { $sections{$_} } @JOB_ORDER) {
  print $rs "    (\n        \"$j\",\n        &[\n" . join('', map { "            \"$_\",\n" } @{ $sections{$j} }) . "        ],\n    ),\n";
}
print $rs "];\n\n/// (slug, job, section, text), grouped by job and section.\n";
print $rs "pub(crate) const SOURCES: &[(&str, &str, &str, &str)] = &[\n";
for my $e (@sorted) {
  print $rs "    (\n        \"$e->{slug}\",\n        \"$e->{job}\",\n        \"$e->{section}\",\n        include_str!(\"../templates/$e->{slug}.md\"),\n    ),\n";
}
print $rs "];\n";
close $rs;
system("rustfmt", "--edition", "2024", "$here/../src/template_list.rs") == 0 or die "rustfmt failed\n";
printf "%d templates (%d generated), %d jobs\n", scalar(@entries), $md_count, scalar(grep { $sections{$_} } @JOB_ORDER);

# The list the cockpit's browser preview (apps/nero-desktop/ui/mock.js) shows in place of the real
# `library_templates` command: same order and fields as the Rust side.
sub js_str { my $s = shift; $s =~ s/\\/\\\\/g; $s =~ s/'/\\'/g; return "'$s'"; }
open my $js, '>:encoding(UTF-8)', "$here/../../../apps/nero-desktop/ui/mock-templates.js" or die $!;
print $js "// Generated by crates/nero-workspace/templates-src/gen.pl for the browser preview. Do not edit.\n";
print $js "window.NERO_MOCK_TEMPLATES = [\n";
for my $e (@sorted) {
  open my $m, '<:encoding(UTF-8)', "$out_dir/$e->{slug}.md" or die $!;
  my $text = do { local $/; <$m> };
  close $m;
  $text =~ s/\r//g;
  my ($title) = $text =~ /^title: "?(.*?)"?$/m;
  $title =~ s/\\"/"/g;
  my ($body) = $text =~ /\A---\n.*?\n---\n(.*)\z/s;
  my ($para) = $body =~ /^# [^\n]*\n\s*\n(.*?)(?:\n\s*\n|\z)/ms;
  $para =~ s/\n/ /g;
  my $steps = () = $body =~ /^#{2,6} .*\{#[^}]+\}\s*$/mg;
  print $js "  { slug: ", js_str($e->{slug}), ", job: ", js_str($e->{job}), ", section: ", js_str($e->{section}),
    ", title: ", js_str($title), ", steps: $steps,\n    summary: ", js_str($para), " },\n";
}
print $js "];\n";
close $js;
